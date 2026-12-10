use crate::errors::{WriterErr, WriterKind};
use crate::keydir::{self, KeyDir};
use crate::logfile::{self, LogFileEntry, LogFileIndex, LogFileIter};
use crate::utils::data_path;
use crate::utils::{Types, list_generation};
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};
use std::{fs::File, io::Write};
use crate::GenerationNumber;

#[derive(Debug)]
pub struct Writer {
    pub generation: GenerationNumber,
    pub active_data_file_size: u64,
    pub max_data_file_size: u64,
    pub active_data_file: File,
    pub dcask_path: PathBuf
}

impl Writer {
    pub fn new(max_data_file_size: u64, dcask_directory: &Path) -> Writer {
        let generation = list_generation(dcask_directory);
        let active_generation = match generation.last(){
           Some(generation) =>  *generation,
           None => 0
        };
        let active_data_file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(data_path(dcask_directory, &active_generation))
            .unwrap();
        let active_data_file_size = active_data_file.metadata().unwrap().len();
        let dcask_path = dcask_directory.to_path_buf();
        Writer {
            generation: active_generation,
            max_data_file_size: max_data_file_size,
            active_data_file: active_data_file,
            active_data_file_size: active_data_file_size,
            dcask_path: dcask_path
        }
    }
    pub fn set(&mut self, key: &str, value: Types, keydir: &mut KeyDir) -> Result<(), WriterErr> {
        let log_file_entry = LogFileEntry {
            key: key.to_string(),
            value: Some(value),
        };
        let log_file_index = self.write_to_active_data_file(log_file_entry)?;
        keydir.index.insert(key.to_string(), log_file_index);
        Ok(())
    }
    fn write_to_active_data_file(
        &mut self,
        logfile: LogFileEntry,
    ) -> Result<logfile::LogFileIndex, WriterErr> {
        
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
        if self.active_data_file_size > self.max_data_file_size {
            self.generation += 1;
            self.merge_data_file();
        }
        
        self.active_data_file
            .seek(std::io::SeekFrom::End(0))
            .map_err(|err| WriterErr {
                kind: WriterKind::Io(err),
            })?;
        
        Ok(logfile::LogFileIndex { offset, len })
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
    pub fn merge_data_file(&self) {
        let list_generations = list_generation(&self.dcask_path);
        let mut file = OpenOptions::new()
            .write(true)
            .read(true)
            .append(true)
            .create(true)
            .open(data_path(&self.dcask_path, &self.generation))
            .unwrap();
        file.seek(std::io::SeekFrom::Start(0)).unwrap();
        let mut keydir = KeyDir::new(&data_path(&self.dcask_path, &self.generation)).unwrap();
        let mut tmp_decoded = HashMap::new();
        struct TmpData {
            len: u64,
            decoded: Vec<u8>
        }
        for generation in list_generations {
            let path = data_path(&self.dcask_path, &generation);
            let iter = LogFileIter::new(path);
            for logfile in iter {
                let logfile = logfile.unwrap();
                let entry = logfile.0;
                let index = logfile.1;
                if entry.value.is_none() {
                    continue;
                } else {
                    let decoded = wincode::serialize(&entry).unwrap();
                    let tmp_data = TmpData {
                        len: index.len,
                        decoded: decoded
                    };
                    tmp_decoded.insert(entry.key.to_string(), tmp_data);
                    println!("Старый данные: Смещение: {:?} | Длинна: {:?} | Ключ: {:?}\n", index.offset, index.len, entry.key);
                }
            }
        }
        for (key, value) in &tmp_decoded {
                        let offset = file.stream_position().unwrap();
                        let index = LogFileIndex {
                            len: value.len,
                            offset: offset
                        };
                        println!("Новые данные: Смещение: {:?} | Длинна: {:?} | Ключ: {:?}\n", index.offset, index.len, key);
                        file.write_all(&value.decoded).unwrap();
                        keydir.index.insert(key.clone(), index);
                        file.seek(std::io::SeekFrom::End(0)).unwrap();
                    }
                    file.seek(std::io::SeekFrom::Start(0)).unwrap();
                    let mut buf = Vec::new();
                    file.read_to_end(&mut buf).unwrap();
                    println!("Байты: {:?}", buf);
    }
}
