use std::io;

use wincode::{ReadError, WriteError};

#[derive(Debug)]
pub struct LogFileErr {
    pub kind: LogFileKind,
}
#[derive(Debug)]
pub enum LogFileKind {
    Io(io::Error),
    ReadErr(ReadError),
}

#[derive(Debug)]
pub struct KeyDirErr {
    pub kind: KeyDirKind,
}

#[derive(Debug)]
pub enum KeyDirKind {
    Io(io::Error),
    LogFile(LogFileErr),
    KeyNotFound,
}

#[derive(Debug)]
pub struct WriterErr {
    pub kind: WriterKind,
}

#[derive(Debug)]
pub enum WriterKind {
    Io(io::Error),
    WriteErr(WriteError),
}

#[derive(Debug)]
pub struct DCaskErr {
    pub kind: DCaskKind,
}

#[derive(Debug)]
pub enum DCaskKind {
    Io(io::Error),
    KeyDirErr(KeyDirErr),
    WriterErr(WriterErr),
    ReadErr(ReadError),
}
