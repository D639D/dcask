use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::GenerationNumber;
use crate::errors::{UtilsErr, UtilsKind};
use wincode::{SchemaRead, SchemaWrite};

#[derive(SchemaRead, SchemaWrite, Debug)]
pub enum Types {
    Int(i32),
    Float(f64),
    Bool(bool),
    Text(String),
}
pub trait ToType {
    fn to_type(self) -> Types;
}

impl ToType for i32 {
    fn to_type(self) -> Types {
        Types::Int(self)
    }
}

impl ToType for f64 {
    fn to_type(self) -> Types {
        Types::Float(self)
    }
}
impl ToType for bool {
    fn to_type(self) -> Types {
        Types::Bool(self)
    }
}
impl ToType for String {
    fn to_type(self) -> Types {
        Types::Text(self)
    }
}

impl ToType for &str {
    fn to_type(self) -> Types {
        let text = self.to_string();
        Types::Text(text)
    }
}

pub fn data_path(dcask: &Path, generation: &GenerationNumber) -> PathBuf {
    dcask.join(format!("{}_dcask.dat", generation))
}

pub fn parse_generation_number(path: PathBuf) -> Result<GenerationNumber, UtilsErr> {
    let file_name = path
        .file_name()
        .ok_or(UtilsErr {
            kind: UtilsKind::FileNotFound,
        })?
        .to_string_lossy();
    let generation = file_name.split("_").next().ok_or(UtilsErr {
        kind: UtilsKind::FileNotFound,
    })?;
    let generation: GenerationNumber = generation.parse().map_err(|err| UtilsErr {
        kind: UtilsKind::Parse(err),
    })?;
    Ok(generation)
}

pub fn list_generation(dcask_dir: &Path) -> Result<Vec<u64>, UtilsErr> {
    let mut list_gen: Vec<GenerationNumber> = Vec::new();
    let entries = fs::read_dir(dcask_dir).map_err(|err| UtilsErr {
        kind: UtilsKind::Io(err),
    })?;
    for entry in entries {
        let entry = entry
            .map_err(|err| UtilsErr {
                kind: UtilsKind::Io(err),
            })?
            .path();
        let gen_num: GenerationNumber = parse_generation_number(entry)?;
        list_gen.push(gen_num);
    }
    Ok(list_gen)
}
