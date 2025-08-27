use serde::Serialize;

#[derive(serde::Deserialize, serde::Serialize, Debug)]
pub enum DataType {
    U8 = 1,
    I16 = 2,
    F32 = 3,
    STRING = 4,
}
impl DataType {
    pub fn value(self) -> u8 {
        match self {
            DataType::U8 => 1,
            DataType::I16 => 2,
            DataType::F32 => 3,
            DataType::STRING => 4,
        }
    }

    pub fn from_code(val: u8) -> Self {
        match val {
            1 => DataType::U8,
            2 => DataType::I16,
            3 => DataType::F32,
            4 => DataType::STRING,
            _ => panic!("Not implented for code {}", val),
        }
    }
}

#[derive(Serialize, serde::Deserialize, Debug, Clone, PartialEq, PartialOrd)]
pub enum AxisKey {
    Str(String),
    U32(u32),
    F64(f64),
}

#[derive(Serialize, serde::Deserialize, Debug, Clone)]
pub enum AxisKeys {
    None,
    Strings(Vec<String>),
    U32(Vec<u32>),
    F64(Vec<f64>),
    // Could add more types if needed
}

impl AxisKeys {
    pub fn len(&self) -> u32 {
        match self {
            AxisKeys::None => 0,
            AxisKeys::Strings(v) => v.len() as u32,
            AxisKeys::U32(v) => v.len() as u32,
            AxisKeys::F64(v) => v.len() as u32,
        }
    }
}
