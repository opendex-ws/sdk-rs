pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum BuyTradeRequest {
    PresetBuyTradeRequest(PresetBuyTradeRequest),

    InlineBuyTradeRequest(InlineBuyTradeRequest),
}

impl BuyTradeRequest {
    pub fn is_preset_buy_trade_request(&self) -> bool {
        matches!(self, Self::PresetBuyTradeRequest(_))
    }

    pub fn is_inline_buy_trade_request(&self) -> bool {
        matches!(self, Self::InlineBuyTradeRequest(_))
    }

    pub fn as_preset_buy_trade_request(&self) -> Option<&PresetBuyTradeRequest> {
        match self {
            Self::PresetBuyTradeRequest(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_preset_buy_trade_request(self) -> Option<PresetBuyTradeRequest> {
        match self {
            Self::PresetBuyTradeRequest(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_inline_buy_trade_request(&self) -> Option<&InlineBuyTradeRequest> {
        match self {
            Self::InlineBuyTradeRequest(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_inline_buy_trade_request(self) -> Option<InlineBuyTradeRequest> {
        match self {
            Self::InlineBuyTradeRequest(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for BuyTradeRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PresetBuyTradeRequest(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::InlineBuyTradeRequest(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
