pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum SiwsMessageBytes {
        String(String),

        IntegerList(Vec<i64>),

        StringToIntegerMap(HashMap<String, i64>),
}

impl SiwsMessageBytes {
    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn is_integer_list(&self) -> bool {
        matches!(self, Self::IntegerList(_))
    }

    pub fn is_string_to_integer_map(&self) -> bool {
        matches!(self, Self::StringToIntegerMap(_))
    }


    pub fn as_string(&self) -> Option<&str> {
        match self {
                    Self::String(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_string(self) -> Option<String> {
        match self {
                    Self::String(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_integer_list(&self) -> Option<&Vec<i64>> {
        match self {
                    Self::IntegerList(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_integer_list(self) -> Option<Vec<i64>> {
        match self {
                    Self::IntegerList(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_string_to_integer_map(&self) -> Option<&HashMap<String, i64>> {
        match self {
                    Self::StringToIntegerMap(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_string_to_integer_map(self) -> Option<HashMap<String, i64>> {
        match self {
                    Self::StringToIntegerMap(value) => Some(value),
                    _ => None,
                }
    }
}
