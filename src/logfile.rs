use crate::codec::Types;

use crate::errors::{LogFileErr, LogFileKind};
use std::fs::File;
use std::io::BufReader;
use std::io::Seek;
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

pub struct LogFileIter<'a> {
    pub reader: BufReader<&'a File>,
}

impl<'a> Iterator for LogFileIter<'a> {
    type Item = Result<(LogFileEntry, LogFileIndex), LogFileErr>;

    fn next(&mut self) -> Option<Self::Item> {
        self.try_next().transpose()
    }
}

impl<'a> LogFileIter<'a> {
    fn try_next(&mut self) -> Result<Option<(LogFileEntry, LogFileIndex)>, LogFileErr> {
        let offset = self.get_pos()?;
        let entry = wincode::deserialize_from::<LogFileEntry>(&mut self.reader).map_err(|err| {
            LogFileErr {
                kind: LogFileKind::ReadErr(err),
            }
        })?;
        let end_offset = self.get_pos()?;
        let len = end_offset - offset;
        Ok(Some((
            entry,
            LogFileIndex {
                offset: offset,
                len: len,
            },
        )))
    }
    fn get_pos(&mut self) -> Result<u64, LogFileErr> {
        self.reader.stream_position().map_err(|err| LogFileErr {
            kind: LogFileKind::Io(err),
        })
    }
}
