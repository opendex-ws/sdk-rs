pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum CancelTradeRequest {
    CancelPendingRequest(CancelPendingRequest),

    CancelAllRequest(CancelAllRequest),
}

impl CancelTradeRequest {
    pub fn is_cancel_pending_request(&self) -> bool {
        matches!(self, Self::CancelPendingRequest(_))
    }

    pub fn is_cancel_all_request(&self) -> bool {
        matches!(self, Self::CancelAllRequest(_))
    }

    pub fn as_cancel_pending_request(&self) -> Option<&CancelPendingRequest> {
        match self {
            Self::CancelPendingRequest(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_cancel_pending_request(self) -> Option<CancelPendingRequest> {
        match self {
            Self::CancelPendingRequest(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_cancel_all_request(&self) -> Option<&CancelAllRequest> {
        match self {
            Self::CancelAllRequest(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_cancel_all_request(self) -> Option<CancelAllRequest> {
        match self {
            Self::CancelAllRequest(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for CancelTradeRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CancelPendingRequest(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CancelAllRequest(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
