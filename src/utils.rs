use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::writer::GenerationNumber;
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

pub fn data_path(dcask: &Path, generation: &GenerationNumber) -> PathBuf {
    dcask.join(format!("{}_dcask.dat", generation))
}

pub fn parse_generation_number(path: PathBuf) -> GenerationNumber {
    let file_name = path.file_name().unwrap().to_string_lossy();
    let generation = file_name.split("_").next().unwrap();
    let generation: GenerationNumber = generation.parse().unwrap();
    generation
}

pub fn list_generation(dcask_dir: &Path) -> Vec<u64> {
    let mut list_gen: Vec<GenerationNumber> = Vec::new();
    let entries = fs::read_dir(dcask_dir).unwrap();
    for entry in entries {
        let entry = entry.unwrap().path();
        let gen_num: GenerationNumber = parse_generation_number(entry);
        list_gen.push(gen_num);
    }
    list_gen
}
