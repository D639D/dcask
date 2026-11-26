use std::{fs::File, io::Seek};

use crate::codec::Types;
use wincode::{SchemaRead, SchemaWrite};
use std::io::BufReader;

#[derive(SchemaRead, SchemaWrite, Debug)]
pub struct LogFileEntry {
    pub key: String,
    pub value: Option<Types>,
}
#[derive(Debug, SchemaRead, SchemaWrite)]
pub struct LogFileIndex {
    pub offset: usize,
    pub len: usize
}

pub struct LogFileIter {
   reader: BufReader<File> 
}

impl Iterator for LogFileIter {
    type Item = LogFileEntry;

    fn next(&mut self) -> Option<Self::Item> {
        match wincode::deserialize_from::<LogFileEntry>(&mut self.reader) {
            
            Ok(log_file_entry) => {
                Some(log_file_entry)
            }
            Err(err) => panic!("123")
        }    
    }
}