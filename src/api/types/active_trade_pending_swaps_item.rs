pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ActiveTradePendingSwapsItem {
    ActiveTradePendingSwapsItemZero(ActiveTradePendingSwapsItemZero),

    ActiveTradePendingSwapsItemOne(ActiveTradePendingSwapsItemOne),
}

impl ActiveTradePendingSwapsItem {
    pub fn is_active_trade_pending_swaps_item_zero(&self) -> bool {
        matches!(self, Self::ActiveTradePendingSwapsItemZero(_))
    }

    pub fn is_active_trade_pending_swaps_item_one(&self) -> bool {
        matches!(self, Self::ActiveTradePendingSwapsItemOne(_))
    }

    pub fn as_active_trade_pending_swaps_item_zero(
        &self,
    ) -> Option<&ActiveTradePendingSwapsItemZero> {
        match self {
            Self::ActiveTradePendingSwapsItemZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_active_trade_pending_swaps_item_zero(
        self,
    ) -> Option<ActiveTradePendingSwapsItemZero> {
        match self {
            Self::ActiveTradePendingSwapsItemZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_active_trade_pending_swaps_item_one(
        &self,
    ) -> Option<&ActiveTradePendingSwapsItemOne> {
        match self {
            Self::ActiveTradePendingSwapsItemOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_active_trade_pending_swaps_item_one(
        self,
    ) -> Option<ActiveTradePendingSwapsItemOne> {
        match self {
            Self::ActiveTradePendingSwapsItemOne(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for ActiveTradePendingSwapsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ActiveTradePendingSwapsItemZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::ActiveTradePendingSwapsItemOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
