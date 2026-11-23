pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum SiwsAccount {
    SiwsAccountZero(SiwsAccountZero),

    SiwsAccountOne(SiwsAccountOne),
}

impl SiwsAccount {
    pub fn is_siws_account_zero(&self) -> bool {
        matches!(self, Self::SiwsAccountZero(_))
    }

    pub fn is_siws_account_one(&self) -> bool {
        matches!(self, Self::SiwsAccountOne(_))
    }

    pub fn as_siws_account_zero(&self) -> Option<&SiwsAccountZero> {
        match self {
            Self::SiwsAccountZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_siws_account_zero(self) -> Option<SiwsAccountZero> {
        match self {
            Self::SiwsAccountZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_siws_account_one(&self) -> Option<&SiwsAccountOne> {
        match self {
            Self::SiwsAccountOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_siws_account_one(self) -> Option<SiwsAccountOne> {
        match self {
            Self::SiwsAccountOne(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for SiwsAccount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SiwsAccountZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::SiwsAccountOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
