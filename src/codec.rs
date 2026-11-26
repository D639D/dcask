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

pub trait EncodeValue {
    type Output;
    fn encode_value(self) -> Self::Output;
}
impl EncodeValue for i32 {
    type Output = [u8; 4];
    fn encode_value(self) -> Self::Output {
        self.to_le_bytes()
    }
}
impl EncodeValue for f64 {
    type Output = [u8; 8];
    fn encode_value(self) -> Self::Output {
        self.to_le_bytes()
    }
}
impl EncodeValue for bool {
    type Output = u8;
    fn encode_value(self) -> Self::Output {
        self as u8
    }
}
impl EncodeValue for String {
    type Output = Vec<u8>;
    fn encode_value(self) -> Self::Output {
        self.as_bytes().to_vec()
    }
}