pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum CustomSignalMetadataValue {
        String(String),

        ExactDecimal(ExactDecimal),

        Boolean(bool),

        StringList(Vec<String>),

        ExactDecimalList(Vec<ExactDecimal>),
}

impl CustomSignalMetadataValue {
    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn is_exact_decimal(&self) -> bool {
        matches!(self, Self::ExactDecimal(_))
    }

    pub fn is_boolean(&self) -> bool {
        matches!(self, Self::Boolean(_))
    }

    pub fn is_string_list(&self) -> bool {
        matches!(self, Self::StringList(_))
    }

    pub fn is_exact_decimal_list(&self) -> bool {
        matches!(self, Self::ExactDecimalList(_))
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

    pub fn as_exact_decimal(&self) -> Option<&ExactDecimal> {
        match self {
                    Self::ExactDecimal(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_exact_decimal(self) -> Option<ExactDecimal> {
        match self {
                    Self::ExactDecimal(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_boolean(&self) -> Option<&bool> {
        match self {
                    Self::Boolean(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_boolean(self) -> Option<bool> {
        match self {
                    Self::Boolean(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_string_list(&self) -> Option<&Vec<String>> {
        match self {
                    Self::StringList(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_string_list(self) -> Option<Vec<String>> {
        match self {
                    Self::StringList(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_exact_decimal_list(&self) -> Option<&Vec<ExactDecimal>> {
        match self {
                    Self::ExactDecimalList(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_exact_decimal_list(self) -> Option<Vec<ExactDecimal>> {
        match self {
                    Self::ExactDecimalList(value) => Some(value),
                    _ => None,
                }
    }
}
