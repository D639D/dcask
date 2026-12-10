use crate::utils::Types;

use crate::errors::{LogFileErr, LogFileKind};
use std::fs::File;
use std::io::BufReader;
use std::io::Seek;
use std::path::PathBuf;
use wincode::{SchemaRead, SchemaWrite};

#[derive(SchemaRead, SchemaWrite, Debug)]
pub struct LogFileEntry {
    pub key: String,
    pub value: Option<Types>,
}
#[derive(Debug, SchemaRead, SchemaWrite)]
pub struct LogFileIndex {
    pub offset: u64,
    pub len: u64,
}
#[derive(Debug)]
pub struct LogFileIter {
    pub _logpath: PathBuf,
    pub reader: BufReader<File>,
}

impl LogFileIter {
    pub fn new(logpath: PathBuf) -> Result<LogFileIter, LogFileErr> {
        let reader = BufReader::new(File::open(&logpath).map_err(|err| LogFileErr {
            kind: LogFileKind::Io(err),
        })?);
        Ok(LogFileIter {
            _logpath: logpath,
            reader: reader,
        })
    }
}

impl Iterator for LogFileIter {
    type Item = Result<(LogFileEntry, LogFileIndex), LogFileErr>;

    fn next(&mut self) -> Option<Self::Item> {
        self.try_next().transpose()
    }
}

impl LogFileIter {
    fn try_next(&mut self) -> Result<Option<(LogFileEntry, LogFileIndex)>, LogFileErr> {
        let offset = self.get_pos()?;
        self.reader
            .seek(std::io::SeekFrom::Start(offset))
            .map_err(|err| LogFileErr {
                kind: LogFileKind::Io(err),
            })?;
        match wincode::deserialize_from::<LogFileEntry>(&mut self.reader) {
            Ok(entry) => {
                let end_offset = self.get_pos()?;
                let len = end_offset - offset;
                Ok(Some((entry, LogFileIndex { offset, len })))
            }
            Err(error) => match error {
                wincode::ReadError::Io(read_io) => match read_io {
                    wincode::io::ReadError::Io(io_error) => match io_error.kind() {
                        std::io::ErrorKind::UnexpectedEof => Ok(None),
                        _ => panic!("Ошибка десериализации файла данных: {}", io_error),
                    },
                    _ => Ok(None),
                },
                _ => panic!("Ошибка десериализации файла данных: {}", error),
            },
        }
    }
    fn get_pos(&mut self) -> Result<u64, LogFileErr> {
        self.reader.stream_position().map_err(|err| LogFileErr {
            kind: LogFileKind::Io(err),
        })
    }
}
