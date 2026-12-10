pub mod errors;
mod keydir;
mod logfile;
pub mod utils;
mod writer;

use std::{fs, io::{Read, Seek}, path::{Path, PathBuf}};
#[derive(Debug)]
pub struct DCask {
    pub writer: writer::Writer,
    pub keydir: keydir::KeyDir,
    pub directory: PathBuf
}

pub type GenerationNumber = u64;
const MAX_DATA_FILE_SIZE: u64 = 2 * 100;
impl DCask {
    pub fn new() -> Result<DCask, errors::DCaskErr> {
        let path = Path::new("dcask/");
        fs::create_dir_all(path).unwrap();
        let writer = writer::Writer::new(MAX_DATA_FILE_SIZE, path);
        let file_path = utils::data_path(path, &writer.generation);
        let keydir = keydir::KeyDir::new(&file_path).map_err(|err| errors::DCaskErr {
                    kind: errors::DCaskKind::KeyDirErr(err),
                })?;
        let path = path.to_path_buf();
        let dcask = DCask { writer, keydir, directory: path};
        Ok(dcask)
    }
    pub fn set<T: utils::ToType>(&mut self, key: &str, value: T) -> Result<(), errors::DCaskErr> {
        self.writer
            .set(key, value.to_type(), &mut self.keydir)
            .map_err(|err| errors::DCaskErr {
                kind: errors::DCaskKind::WriterErr(err),
            })?;
        Ok(())
    }
    pub fn get(&mut self, key: &str) -> Result<Option<utils::Types>, errors::DCaskErr> {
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
    pub fn delete(&mut self, key: &str) -> Result<(), errors::DCaskErr> {
        self.writer
            .delete(key, &mut self.keydir)
            .map_err(|err| errors::DCaskErr {
                kind: errors::DCaskKind::WriterErr(err),
            })?;
        Ok(())
    }
}