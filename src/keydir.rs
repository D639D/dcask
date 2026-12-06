use crate::errors::{KeyDirErr, KeyDirKind};
use crate::logfile::{LogFileIndex, LogFileIter};
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;

#[derive(Debug)]
pub struct KeyDir {
    pub index: HashMap<String, LogFileIndex>,
}
impl KeyDir {
    pub fn new(file: &File) -> Result<KeyDir, KeyDirErr> {
        let data_file = BufReader::new(file);
        let mut keydir = KeyDir {
            index: HashMap::new(),
        };
        index_recovery(&mut keydir, data_file)?;
        Ok(keydir)
    }
    pub fn get(&self, key: &str) -> Result<&LogFileIndex, KeyDirErr> {
        self.index.get(key).ok_or_else(|| KeyDirErr {
            kind: KeyDirKind::KeyNotFound,
        })
    }
    pub fn delete(&mut self, key: &str) {
        self.index.remove(key);
    }
}

pub fn index_recovery(keydir: &mut KeyDir, data_file: BufReader<&File>) -> Result<(), KeyDirErr> {
    let iterator = LogFileIter { reader: data_file };
    for logfile in iterator {
        let logfile = logfile.map_err(|err| KeyDirErr {
            kind: KeyDirKind::LogFile(err),
        })?;
        let entry = logfile.0;
        let index = logfile.1;
        if entry.value.is_none() {
            keydir.index.remove(&entry.key);
        } else {
            keydir.index.insert(entry.key, index);
        }
    }
    Ok(())
}
