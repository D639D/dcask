pub mod errors;
mod keydir;
mod logfile;
pub mod utils;
mod writer;

use std::io::{Read, Seek};

pub struct DCask {
    pub writer: writer::Writer,
    pub keydir: keydir::KeyDir,
}

impl DCask {
    //pub fn new(name: &str) -> Result<DCask, errors::DCaskErr> {

    //let keydir = keydir::KeyDir::new(&file).map_err(|err| errors::DCaskErr {
    //       kind: errors::DCaskKind::KeyDirErr(err),
    //  })?;
    // let writer = writer::Writer {
    //   active_data_file: file,
    // };
    //Ok(DCask {
    //  writer,
    //keydir,
    //})
    //}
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

#[cfg(test)]
mod test {
    use rand::RngExt;

    #[test]
    fn test_set() {
        let name = format!("{:5}", rand::rng().random_range(0..9999));
    }
}
