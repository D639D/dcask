use std::{io, num::ParseIntError};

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
    LogFileErr(LogFileErr),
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
    KeyDirErr(KeyDirErr),
    LogFileErr(LogFileErr),
    Utils(UtilsErr),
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

#[derive(Debug)]
pub enum UtilsKind {
    Io(io::Error),
    Parse(ParseIntError),
    FileNotFound,
}

#[derive(Debug)]
pub struct UtilsErr {
    pub kind: UtilsKind,
}
