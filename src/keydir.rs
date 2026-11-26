use std::collections::HashMap;
use crate::logfile::LogFileIndex;

pub struct KeyDir {
    pub index: HashMap<String, LogFileIndex>,
}
impl KeyDir {
    pub fn get(&self, key: &str) -> &LogFileIndex {
        self.index.get(key).unwrap()
    }
}