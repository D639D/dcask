use crate::codec::Types;
use crate::errors::{WriterErr, WriterKind};
use crate::keydir::KeyDir;
use crate::logfile::{self, LogFileEntry};
use std::io::{Read, Seek};
use std::{fs::File, io::Write};

pub struct Writer {
    pub active_data_file: File,
}

impl Writer {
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
}
