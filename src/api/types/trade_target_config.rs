pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum TradeTargetConfig {
    TradeTargetConfigZero(TradeTargetConfigZero),

    TradeTargetConfigOne(TradeTargetConfigOne),
}

impl TradeTargetConfig {
    pub fn is_trade_target_config_zero(&self) -> bool {
        matches!(self, Self::TradeTargetConfigZero(_))
    }

    pub fn is_trade_target_config_one(&self) -> bool {
        matches!(self, Self::TradeTargetConfigOne(_))
    }

    pub fn as_trade_target_config_zero(&self) -> Option<&TradeTargetConfigZero> {
        match self {
            Self::TradeTargetConfigZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_target_config_zero(self) -> Option<TradeTargetConfigZero> {
        match self {
            Self::TradeTargetConfigZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_target_config_one(&self) -> Option<&TradeTargetConfigOne> {
        match self {
            Self::TradeTargetConfigOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_target_config_one(self) -> Option<TradeTargetConfigOne> {
        match self {
            Self::TradeTargetConfigOne(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for TradeTargetConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TradeTargetConfigZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeTargetConfigOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
