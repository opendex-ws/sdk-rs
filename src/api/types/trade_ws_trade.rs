pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum TradeWsTrade {
    ActiveTrade(ActiveTrade),

    CompletedTrade(CompletedTrade),
}

impl TradeWsTrade {
    pub fn is_active_trade(&self) -> bool {
        matches!(self, Self::ActiveTrade(_))
    }

    pub fn is_completed_trade(&self) -> bool {
        matches!(self, Self::CompletedTrade(_))
    }

    pub fn as_active_trade(&self) -> Option<&ActiveTrade> {
        match self {
            Self::ActiveTrade(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_active_trade(self) -> Option<ActiveTrade> {
        match self {
            Self::ActiveTrade(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_completed_trade(&self) -> Option<&CompletedTrade> {
        match self {
            Self::CompletedTrade(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_completed_trade(self) -> Option<CompletedTrade> {
        match self {
            Self::CompletedTrade(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for TradeWsTrade {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ActiveTrade(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CompletedTrade(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
