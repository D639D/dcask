pub mod errors;
mod keydir;
mod logfile;
mod utils;
mod writer;

use std::{
    fs,
    io::{Read, Seek},
    path::Path,
};
#[derive(Debug)]
pub struct DCask {
    writer: writer::Writer,
    keydir: keydir::KeyDir,
}

pub(crate) type GenerationNumber = u64;
const MAX_DATA_FILE_SIZE: u64 = 2 * 1024 * 1024 * 1024;
impl DCask {
    pub fn new() -> Result<DCask, errors::DCaskErr> {
        let path = Path::new("dcask/");
        fs::create_dir_all(path).map_err(|err| errors::DCaskErr {
            kind: errors::DCaskKind::Io(err),
        })?;
        let writer =
            writer::Writer::new(MAX_DATA_FILE_SIZE, path).map_err(|err| errors::DCaskErr {
                kind: errors::DCaskKind::WriterErr(err),
            })?;
        let file_path = utils::data_path(path, &writer.generation);
        let keydir = keydir::KeyDir::new(&file_path).map_err(|err| errors::DCaskErr {
            kind: errors::DCaskKind::KeyDirErr(err),
        })?;
        let dcask = DCask { writer, keydir };
        Ok(dcask)
    }
    pub fn set<T: utils::ToType>(&mut self, key: &str, value: T) -> Result<(), errors::DCaskErr> {
        let new_keydir = self
            .writer
            .set(key, value.to_type(), &mut self.keydir)
            .map_err(|err| errors::DCaskErr {
                kind: errors::DCaskKind::WriterErr(err),
            })?;
        if let Some(v) = new_keydir {
            self.keydir = v
        }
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
            .map_err(|err| errors::DCaskErr {
                kind: errors::DCaskKind::Io(err),
            })?;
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

#[cfg(test)]
mod test {
    use std::path::Path;

    use crate::keydir::KeyDir;
    use crate::utils::Types;
    use crate::writer::Writer;
    use crate::{DCask, utils};
    use std::fs;

    fn delete_dir(path: &Path) {
        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn write_get() {
        let mut db = DCask::new().unwrap();
        db.set("key1", 1).unwrap();
        db.set("key2", 1.0).unwrap();
        db.set("key3", String::from("1")).unwrap();
        db.set("key4", true).unwrap();

        let int = db.get("key1").unwrap();
        let float = db.get("key2").unwrap();
        let txt = db.get("key3").unwrap();
        let bool = db.get("key4").unwrap();
        if let Some(Types::Int(v)) = int {
            assert_eq!(v, 1)
        }
        if let Some(Types::Float(v)) = float {
            assert_eq!(v, 1.0)
        }
        if let Some(Types::Text(v)) = txt {
            assert_eq!(v, String::from("1"))
        }
        if let Some(Types::Bool(v)) = bool {
            assert_eq!(v, true)
        }
        let path = Path::new("dcask/");
        delete_dir(path);
    }

    #[test]
    fn rewrite() {
        let mut db = DCask::new().unwrap();
        db.set("key1", 1).unwrap();
        db.set("key1", 2).unwrap();

        let result = db.get("key1").unwrap();
        let path = Path::new("dcask/");
        delete_dir(path);
        if let Some(Types::Int(v)) = result {
            assert_eq!(v, 2)
        }
    }

    #[test]
    fn delete() {
        let mut db = DCask::new().unwrap();
        db.set("key", 1).unwrap();
        db.delete("key").unwrap();
        let result = db.get("key");
        let path = Path::new("dcask/");
        delete_dir(path);
        assert!(result.is_err(), "Ожидал ошибку, получил {:?}", result);
    }

    #[test]
    fn reboot() {
        {
            let mut db = DCask::new().unwrap();
            db.set("key1", 1).unwrap();
            db.set("key2", 2.0).unwrap();
            db.set("key3", true).unwrap();
            db.delete("key1").unwrap();
        }
        let mut db = DCask::new().unwrap();
        let int_deleted = db.get("key1");
        let float = db.get("key2").unwrap();
        let bool = db.get("key3").unwrap();
        let path = Path::new("dcask/");
        delete_dir(path);

        if let Some(Types::Float(v)) = float {
            assert_eq!(v, 2.0)
        }
        if let Some(Types::Bool(v)) = bool {
            assert_eq!(v, true)
        }
        assert!(
            int_deleted.is_err(),
            "Ожидал ошибку, получил {:?}",
            int_deleted
        );
    }

    #[test]
    fn write_to_file_and_rotate() {
        {
            let path = Path::new("dcask/");
            fs::create_dir_all(path).unwrap();
            let writer = Writer::new(50, path).unwrap();
            let file_path = utils::data_path(path, &writer.generation);
            let keydir = KeyDir::new(&file_path).unwrap();
            let mut db = DCask {
                writer: writer,
                keydir: keydir,
            };
            db.set("key", 1).unwrap();
            db.set("key2", 2).unwrap();
            db.delete("key1").unwrap();
            let result = db.get("key2").unwrap();
            if let Some(Types::Int(v)) = result {
                assert_eq!(v, 2)
            }
        }
        let mut db = DCask::new().unwrap();
        let result = db.get("key2").unwrap();
        let path = Path::new("dcask/");
        delete_dir(path);
        if let Some(Types::Int(v)) = result {
            assert_eq!(v, 2)
        }
    }
}
