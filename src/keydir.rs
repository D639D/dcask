use crate::errors::{KeyDirErr, KeyDirKind};
use crate::logfile::{LogFileIndex, LogFileIter};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct KeyDir {
    pub index: HashMap<String, LogFileIndex>,
}
impl KeyDir {
    pub fn new(path: &Path) -> Result<KeyDir, KeyDirErr> {
        let mut keydir = KeyDir {
            index: HashMap::new(),
        };
        let path = path.to_path_buf();
        index_recovery(&mut keydir, path)?;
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

pub fn index_recovery(keydir: &mut KeyDir, logpath: PathBuf) -> Result<(), KeyDirErr> {
    let iterator = LogFileIter::new(logpath).map_err(|err| KeyDirErr {
        kind: KeyDirKind::LogFileErr(err),
    })?;
    for logfile in iterator {
        let logfile = logfile.map_err(|err| KeyDirErr {
            kind: KeyDirKind::LogFileErr(err),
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
