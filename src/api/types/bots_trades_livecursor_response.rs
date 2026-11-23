pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum BotsTradesLivecursorResponse {
    ActiveTradesResponse(ActiveTradesResponse),

    CompletedTradesResponse(CompletedTradesResponse),
}

impl BotsTradesLivecursorResponse {
    pub fn is_active_trades_response(&self) -> bool {
        matches!(self, Self::ActiveTradesResponse(_))
    }

    pub fn is_completed_trades_response(&self) -> bool {
        matches!(self, Self::CompletedTradesResponse(_))
    }

    pub fn as_active_trades_response(&self) -> Option<&ActiveTradesResponse> {
        match self {
            Self::ActiveTradesResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_active_trades_response(self) -> Option<ActiveTradesResponse> {
        match self {
            Self::ActiveTradesResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_completed_trades_response(&self) -> Option<&CompletedTradesResponse> {
        match self {
            Self::CompletedTradesResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_completed_trades_response(self) -> Option<CompletedTradesResponse> {
        match self {
            Self::CompletedTradesResponse(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for BotsTradesLivecursorResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ActiveTradesResponse(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CompletedTradesResponse(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
