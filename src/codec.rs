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
