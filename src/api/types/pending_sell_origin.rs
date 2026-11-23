pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum PendingSellOrigin {
    PendingSellOriginType(PendingSellOriginType),

    PendingSellOriginOne(PendingSellOriginOne),
}

impl PendingSellOrigin {
    pub fn is_pending_sell_origin_type(&self) -> bool {
        matches!(self, Self::PendingSellOriginType(_))
    }

    pub fn is_pending_sell_origin_one(&self) -> bool {
        matches!(self, Self::PendingSellOriginOne(_))
    }

    pub fn as_pending_sell_origin_type(&self) -> Option<&PendingSellOriginType> {
        match self {
            Self::PendingSellOriginType(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_pending_sell_origin_type(self) -> Option<PendingSellOriginType> {
        match self {
            Self::PendingSellOriginType(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_pending_sell_origin_one(&self) -> Option<&PendingSellOriginOne> {
        match self {
            Self::PendingSellOriginOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_pending_sell_origin_one(self) -> Option<PendingSellOriginOne> {
        match self {
            Self::PendingSellOriginOne(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for PendingSellOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PendingSellOriginType(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::PendingSellOriginOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
