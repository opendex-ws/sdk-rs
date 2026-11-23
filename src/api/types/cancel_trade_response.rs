pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum CancelTradeResponse {
    AbortTradeResponse(AbortTradeResponse),

    AbortAllTradeResponse(AbortAllTradeResponse),
}

impl CancelTradeResponse {
    pub fn is_abort_trade_response(&self) -> bool {
        matches!(self, Self::AbortTradeResponse(_))
    }

    pub fn is_abort_all_trade_response(&self) -> bool {
        matches!(self, Self::AbortAllTradeResponse(_))
    }

    pub fn as_abort_trade_response(&self) -> Option<&AbortTradeResponse> {
        match self {
            Self::AbortTradeResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_abort_trade_response(self) -> Option<AbortTradeResponse> {
        match self {
            Self::AbortTradeResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_abort_all_trade_response(&self) -> Option<&AbortAllTradeResponse> {
        match self {
            Self::AbortAllTradeResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_abort_all_trade_response(self) -> Option<AbortAllTradeResponse> {
        match self {
            Self::AbortAllTradeResponse(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for CancelTradeResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AbortTradeResponse(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::AbortAllTradeResponse(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
