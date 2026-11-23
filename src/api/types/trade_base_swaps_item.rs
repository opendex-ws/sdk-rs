pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum TradeBaseSwapsItem {
    TradeBaseSwapsItemZero(TradeBaseSwapsItemZero),

    TradeBaseSwapsItemOne(TradeBaseSwapsItemOne),
}

impl TradeBaseSwapsItem {
    pub fn is_trade_base_swaps_item_zero(&self) -> bool {
        matches!(self, Self::TradeBaseSwapsItemZero(_))
    }

    pub fn is_trade_base_swaps_item_one(&self) -> bool {
        matches!(self, Self::TradeBaseSwapsItemOne(_))
    }

    pub fn as_trade_base_swaps_item_zero(&self) -> Option<&TradeBaseSwapsItemZero> {
        match self {
            Self::TradeBaseSwapsItemZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_base_swaps_item_zero(self) -> Option<TradeBaseSwapsItemZero> {
        match self {
            Self::TradeBaseSwapsItemZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_base_swaps_item_one(&self) -> Option<&TradeBaseSwapsItemOne> {
        match self {
            Self::TradeBaseSwapsItemOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_base_swaps_item_one(self) -> Option<TradeBaseSwapsItemOne> {
        match self {
            Self::TradeBaseSwapsItemOne(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for TradeBaseSwapsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TradeBaseSwapsItemZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeBaseSwapsItemOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
