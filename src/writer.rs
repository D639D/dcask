use crate::GenerationNumber;
use crate::errors::{WriterErr, WriterKind};
use crate::keydir::KeyDir;
use crate::logfile::{self, LogFileEntry, LogFileIndex, LogFileIter};
use crate::utils::data_path;
use crate::utils::{Types, list_generation};
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};
use std::{fs::File, io::Write};

#[derive(Debug)]
pub struct Writer {
    pub generation: GenerationNumber,
    pub active_data_file_size: u64,
    pub max_data_file_size: u64,
    pub active_data_file: File,
    pub dcask_path: PathBuf,
}

impl Writer {
    pub fn new(max_data_file_size: u64, dcask_directory: &Path) -> Result<Writer, WriterErr> {
        let generation = list_generation(dcask_directory).map_err(|err| WriterErr {
            kind: WriterKind::Utils(err),
        })?;
        let active_generation = match generation.last() {
            Some(generation) => *generation,
            None => 0,
        };
        let active_data_file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(data_path(dcask_directory, &active_generation))
            .map_err(|err| WriterErr {
                kind: WriterKind::Io(err),
            })?;
        let active_data_file_size = active_data_file
            .metadata()
            .map_err(|err| WriterErr {
                kind: WriterKind::Io(err),
            })?
            .len();
        let dcask_path = dcask_directory.to_path_buf();
        Ok(Writer {
            generation: active_generation,
            max_data_file_size: max_data_file_size,
            active_data_file: active_data_file,
            active_data_file_size: active_data_file_size,
            dcask_path: dcask_path,
        })
    }
    pub fn set(
        &mut self,
        key: &str,
        value: Types,
        keydir: &mut KeyDir,
    ) -> Result<Option<KeyDir>, WriterErr> {
        let log_file_entry = LogFileEntry {
            key: key.to_string(),
            value: Some(value),
        };
        let (log_file_index, new_keydir) = self.write_to_active_data_file(log_file_entry)?;
        keydir.index.insert(key.to_string(), log_file_index);
        Ok(new_keydir)
    }
    fn write_to_active_data_file(
        &mut self,
        logfile: LogFileEntry,
    ) -> Result<(logfile::LogFileIndex, Option<KeyDir>), WriterErr> {
        self.active_data_file
            .seek(std::io::SeekFrom::End(0))
            .map_err(|err| WriterErr {
                kind: WriterKind::Io(err),
            })?;

        let offset = self
            .active_data_file
            .stream_position()
            .map_err(|err| WriterErr {
                kind: WriterKind::Io(err),
            })?;

        let encoded = wincode::serialize(&logfile).map_err(|err| WriterErr {
            kind: WriterKind::WriteErr(err),
        })?;

        let len = encoded.len() as u64;
        self.active_data_file
            .write_all(&encoded)
            .map_err(|err| WriterErr {
                kind: WriterKind::Io(err),
            })?;
        self.active_data_file_size += len;
        let keydir = if self.active_data_file_size > self.max_data_file_size {
            self.generation += 1;
            Some(self.merge_data_file()?)
        } else {
            None
        };

        self.active_data_file
            .seek(std::io::SeekFrom::End(0))
            .map_err(|err| WriterErr {
                kind: WriterKind::Io(err),
            })?;

        Ok((logfile::LogFileIndex { offset, len }, keydir))
    }
    pub fn delete(&mut self, key: &str, keydir: &mut KeyDir) -> Result<(), WriterErr> {
        let log_file_entry = LogFileEntry {
            key: key.to_string(),
            value: None,
        };
        self.write_to_active_data_file(log_file_entry)?;
        keydir.delete(key);
        Ok(())
    }
    pub fn merge_data_file(&mut self) -> Result<KeyDir, WriterErr> {
        let list_generations = list_generation(&self.dcask_path).map_err(|err| WriterErr {
            kind: WriterKind::Utils(err),
        })?;
        let mut file = OpenOptions::new()
            .write(true)
            .read(true)
            .append(true)
            .create(true)
            .open(data_path(&self.dcask_path, &self.generation))
            .map_err(|err| WriterErr {
                kind: WriterKind::Io(err),
            })?;
        file.seek(std::io::SeekFrom::Start(0))
            .map_err(|err| WriterErr {
                kind: WriterKind::Io(err),
            })?;
        let mut keydir =
            KeyDir::new(&data_path(&self.dcask_path, &self.generation)).map_err(|err| {
                WriterErr {
                    kind: WriterKind::KeyDirErr(err),
                }
            })?;
        let mut tmp_decoded = HashMap::new();
        struct TmpData {
            len: u64,
            decoded: Vec<u8>,
        }
        for generation in list_generations {
            let path = data_path(&self.dcask_path, &generation);
            let iter = LogFileIter::new(path).map_err(|err| WriterErr {
                kind: WriterKind::LogFileErr(err),
            })?;
            for logfile in iter {
                let logfile = logfile.map_err(|err| WriterErr {
                    kind: WriterKind::LogFileErr(err),
                })?;
                let entry = logfile.0;
                let index = logfile.1;
                if entry.value.is_none() {
                    continue;
                } else {
                    let decoded = wincode::serialize(&entry).map_err(|err| WriterErr {
                        kind: WriterKind::WriteErr(err),
                    })?;
                    let tmp_data = TmpData {
                        len: index.len,
                        decoded: decoded,
                    };
                    tmp_decoded.insert(entry.key.to_string(), tmp_data);
                }
            }
        }
        for (key, value) in &tmp_decoded {
            let offset = file.stream_position().map_err(|err| WriterErr {
                kind: WriterKind::Io(err),
            })?;
            let index = LogFileIndex {
                len: value.len,
                offset: offset,
            };
            file.write_all(&value.decoded).map_err(|err| WriterErr {
                kind: WriterKind::Io(err),
            })?;
            self.active_data_file_size += index.len;
            keydir.index.insert(key.clone(), index);
            file.seek(std::io::SeekFrom::End(0))
                .map_err(|err| WriterErr {
                    kind: WriterKind::Io(err),
                })?;
        }
        file.seek(std::io::SeekFrom::Start(0))
            .map_err(|err| WriterErr {
                kind: WriterKind::Io(err),
            })?;
        let mut buf = Vec::new();
        file.read_to_end(&mut buf).map_err(|err| WriterErr {
            kind: WriterKind::Io(err),
        })?;
        self.active_data_file = file;
        Ok(keydir)
    }
}
