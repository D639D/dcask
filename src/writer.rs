use crate::codec::Types;
use crate::keydir::{self, KeyDir};
use crate::logfile::{self, LogFileEntry, LogFileIndex};
use std::io::Seek;
use std::{fs::File, io::Write};

pub struct Writer {
    pub active_data_file: File,
}

impl Writer {
    pub fn set(&mut self, key: &str, value: Types, keydir: &mut KeyDir) {
        let log_file_entry = LogFileEntry {
            key: key.to_string(),
            value: Some(value),
        };
        let key_dir_entry = self.write_to_active_data_file(log_file_entry);
        keydir.index.insert(key.to_string(), key_dir_entry);
    }
    fn write_to_active_data_file(&mut self, logfile: LogFileEntry) -> logfile::LogFileIndex {
        let offset = self.active_data_file.stream_position().unwrap() as usize;
        let encoded = wincode::serialize(&logfile).unwrap();
        let len = encoded.len();
        self.active_data_file.write_all(&encoded).unwrap();
        logfile::LogFileIndex { offset, len }
    }
}
