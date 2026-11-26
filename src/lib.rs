use crate::codec::Types;
use crate::{codec::ToType, logfile::LogFileEntry};
use crate::keydir::KeyDir;
use std::{collections::HashMap, fs::OpenOptions, io::{Read, Seek}};

mod codec;
mod keydir;
mod logfile;
mod writer;

pub struct DCask {
    pub writer: writer::Writer,
    pub keydir: keydir::KeyDir,
}

impl DCask {
    pub fn new(name: &str) -> DCask {
        let keydir = KeyDir {
            index: HashMap::new(),
        };
        let file = OpenOptions::new()
            .truncate(true)
            .read(true)
            .write(true)
            .create(true)
            .open(name)
            .unwrap();
        let writer = writer::Writer {
            active_data_file: file,
        };
        DCask { writer, keydir }
    }
    pub fn set<T: ToType>(&mut self, key: &str, value: T) {
        self.writer.set(key, value.to_type(), &mut self.keydir);
    }
    pub fn get(&mut self, key: &str) -> Option<Types> {
        let index = self.keydir.get(key);
        let offset = index.offset;
        let len = index.len;
        let mut buf = vec![0; len];
        self.writer.active_data_file.seek(std::io::SeekFrom::Start(offset as u64)).unwrap();
        self.writer.active_data_file.read(&mut buf).unwrap();
        let value: LogFileEntry = wincode::deserialize(&buf).unwrap();
        value.value
        
    }
}
