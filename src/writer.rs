use crate::errors::{WriterErr, WriterKind};
use crate::keydir::KeyDir;
use crate::logfile::{self, LogFileEntry};
use crate::utils::data_path;
use crate::utils::{Types, list_generation, parse_generation_number};
use std::fs::OpenOptions;
use std::io::Seek;
use std::path::{Path, PathBuf};
use std::{fs::File, io::Write};

const MAX_DATA_FILE_SIZE: u64 = 2 * 1024 * 1024 * 1024;
pub type GenerationNumber = u64;

pub struct Writer {
    pub generation: GenerationNumber,
    pub active_data_file_size: u64,
    pub max_data_file_size: u64,
    pub active_data_file: File,
}

impl Writer {
    pub fn new(max_data_file_size: u64, dcask_directory: &Path) -> Writer {
        let generation = list_generation(dcask_directory);
        let gen_last = generation.last().unwrap();
        let active_data_file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(data_path(dcask_directory, gen_last))
            .unwrap();
        let active_data_file_size = active_data_file.metadata().unwrap().len();
        Writer {
            generation: *gen_last,
            max_data_file_size: MAX_DATA_FILE_SIZE,
            active_data_file: active_data_file,
            active_data_file_size: active_data_file_size,
        }
    }
    pub fn set(&mut self, key: &str, value: Types, keydir: &mut KeyDir) -> Result<(), WriterErr> {
        let log_file_entry = LogFileEntry {
            key: key.to_string(),
            value: Some(value),
        };
        let key_dir_entry = self.write_to_active_data_file(log_file_entry)?;
        keydir.index.insert(key.to_string(), key_dir_entry);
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
    pub fn merge_data_file(&self) {}
}
