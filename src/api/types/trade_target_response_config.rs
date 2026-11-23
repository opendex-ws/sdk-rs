pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum TradeTargetResponseConfig {
    TradeTargetResponseConfigZero(TradeTargetResponseConfigZero),

    TradeTargetResponseConfigOne(TradeTargetResponseConfigOne),
}

impl TradeTargetResponseConfig {
    pub fn is_trade_target_response_config_zero(&self) -> bool {
        matches!(self, Self::TradeTargetResponseConfigZero(_))
    }

    pub fn is_trade_target_response_config_one(&self) -> bool {
        matches!(self, Self::TradeTargetResponseConfigOne(_))
    }

    pub fn as_trade_target_response_config_zero(&self) -> Option<&TradeTargetResponseConfigZero> {
        match self {
            Self::TradeTargetResponseConfigZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_target_response_config_zero(self) -> Option<TradeTargetResponseConfigZero> {
        match self {
            Self::TradeTargetResponseConfigZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_target_response_config_one(&self) -> Option<&TradeTargetResponseConfigOne> {
        match self {
            Self::TradeTargetResponseConfigOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_target_response_config_one(self) -> Option<TradeTargetResponseConfigOne> {
        match self {
            Self::TradeTargetResponseConfigOne(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for TradeTargetResponseConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TradeTargetResponseConfigZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeTargetResponseConfigOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
