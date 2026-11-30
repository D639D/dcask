mod codec;
pub mod errors;
mod keydir;
mod logfile;
mod writer;

use std::fs::OpenOptions;
use std::io::{Read, Seek};

pub struct DCask {
    pub writer: writer::Writer,
    pub keydir: keydir::KeyDir,
}

impl DCask {
    pub fn new(name: &str) -> Result<DCask, errors::DCaskErr> {
        let file = OpenOptions::new()
            .append(true)
            .read(true)
            .write(true)
            .create(true)
            .open(name)
            .unwrap();
        let keydir = keydir::KeyDir::new(&file).map_err(|err| errors::DCaskErr {
            kind: errors::DCaskKind::KeyDirErr(err),
        })?;
        let writer = writer::Writer {
            active_data_file: file,
        };
        Ok(DCask { writer, keydir })
    }
    pub fn set<T: codec::ToType>(&mut self, key: &str, value: T) -> Result<(), errors::DCaskErr> {
        self.writer
            .set(key, value.to_type(), &mut self.keydir)
            .map_err(|err| errors::DCaskErr {
                kind: errors::DCaskKind::WriterErr(err),
            })?;
        Ok(())
    }
    pub fn get(&mut self, key: &str) -> Result<Option<codec::Types>, errors::DCaskErr> {
        let index = self.keydir.get(key).map_err(|err| errors::DCaskErr {
            kind: errors::DCaskKind::KeyDirErr(err),
        })?;
        let offset = index.offset;
        let len = index.len as usize;
        let mut buf = vec![0; len];
        self.writer
            .active_data_file
            .seek(std::io::SeekFrom::Start(offset as u64))
            .unwrap();
        self.writer
            .active_data_file
            .read(&mut buf)
            .map_err(|err| errors::DCaskErr {
                kind: errors::DCaskKind::Io(err),
            })?;
        let value: logfile::LogFileEntry =
            wincode::deserialize(&buf).map_err(|err| errors::DCaskErr {
                kind: errors::DCaskKind::ReadErr(err),
            })?;
        Ok(value.value)
    }
}
