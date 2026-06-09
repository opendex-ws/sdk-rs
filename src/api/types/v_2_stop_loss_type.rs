pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum V2StopLossType {
    V2StopLossTypeZero(V2StopLossTypeZero),

    V2StopLossTypeOne(V2StopLossTypeOne),
}

impl V2StopLossType {
    pub fn is_v2stop_loss_type_zero(&self) -> bool {
        matches!(self, Self::V2StopLossTypeZero(_))
    }

    pub fn is_v2stop_loss_type_one(&self) -> bool {
        matches!(self, Self::V2StopLossTypeOne(_))
    }

    pub fn as_v2stop_loss_type_zero(&self) -> Option<&V2StopLossTypeZero> {
        match self {
            Self::V2StopLossTypeZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_v2stop_loss_type_zero(self) -> Option<V2StopLossTypeZero> {
        match self {
            Self::V2StopLossTypeZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_v2stop_loss_type_one(&self) -> Option<&V2StopLossTypeOne> {
        match self {
            Self::V2StopLossTypeOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_v2stop_loss_type_one(self) -> Option<V2StopLossTypeOne> {
        match self {
            Self::V2StopLossTypeOne(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for V2StopLossType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::V2StopLossTypeZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::V2StopLossTypeOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
