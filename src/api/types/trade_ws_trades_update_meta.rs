pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum TradeWsTradesUpdateMeta {
    TradeWsTradesUpdateMetaZero(TradeWsTradesUpdateMetaZero),

    TradeWsTradesUpdateMetaOne(TradeWsTradesUpdateMetaOne),

    TradeWsTradesUpdateMetaTwo(TradeWsTradesUpdateMetaTwo),

    TradeWsTradesUpdateMetaThree(TradeWsTradesUpdateMetaThree),

    TradeWsTradesUpdateMetaFour(TradeWsTradesUpdateMetaFour),

    TradeWsTradesUpdateMetaFive(TradeWsTradesUpdateMetaFive),

    TradeWsTradesUpdateMetaSix(TradeWsTradesUpdateMetaSix),

    TradeWsTradesUpdateMetaSeven(TradeWsTradesUpdateMetaSeven),

    TradeWsTradesUpdateMetaEight(TradeWsTradesUpdateMetaEight),

    TradeWsTradesUpdateMetaNine(TradeWsTradesUpdateMetaNine),

    TradeWsTradesUpdateMetaTen(TradeWsTradesUpdateMetaTen),

    TradeWsTradesUpdateMetaEleven(TradeWsTradesUpdateMetaEleven),

    TradeWsTradesUpdateMetaTwelve(TradeWsTradesUpdateMetaTwelve),

    TradeWsTradesUpdateMetaThirteen(TradeWsTradesUpdateMetaThirteen),
}

impl TradeWsTradesUpdateMeta {
    pub fn is_trade_ws_trades_update_meta_zero(&self) -> bool {
        matches!(self, Self::TradeWsTradesUpdateMetaZero(_))
    }

    pub fn is_trade_ws_trades_update_meta_one(&self) -> bool {
        matches!(self, Self::TradeWsTradesUpdateMetaOne(_))
    }

    pub fn is_trade_ws_trades_update_meta_two(&self) -> bool {
        matches!(self, Self::TradeWsTradesUpdateMetaTwo(_))
    }

    pub fn is_trade_ws_trades_update_meta_three(&self) -> bool {
        matches!(self, Self::TradeWsTradesUpdateMetaThree(_))
    }

    pub fn is_trade_ws_trades_update_meta_four(&self) -> bool {
        matches!(self, Self::TradeWsTradesUpdateMetaFour(_))
    }

    pub fn is_trade_ws_trades_update_meta_five(&self) -> bool {
        matches!(self, Self::TradeWsTradesUpdateMetaFive(_))
    }

    pub fn is_trade_ws_trades_update_meta_six(&self) -> bool {
        matches!(self, Self::TradeWsTradesUpdateMetaSix(_))
    }

    pub fn is_trade_ws_trades_update_meta_seven(&self) -> bool {
        matches!(self, Self::TradeWsTradesUpdateMetaSeven(_))
    }

    pub fn is_trade_ws_trades_update_meta_eight(&self) -> bool {
        matches!(self, Self::TradeWsTradesUpdateMetaEight(_))
    }

    pub fn is_trade_ws_trades_update_meta_nine(&self) -> bool {
        matches!(self, Self::TradeWsTradesUpdateMetaNine(_))
    }

    pub fn is_trade_ws_trades_update_meta_ten(&self) -> bool {
        matches!(self, Self::TradeWsTradesUpdateMetaTen(_))
    }

    pub fn is_trade_ws_trades_update_meta_eleven(&self) -> bool {
        matches!(self, Self::TradeWsTradesUpdateMetaEleven(_))
    }

    pub fn is_trade_ws_trades_update_meta_twelve(&self) -> bool {
        matches!(self, Self::TradeWsTradesUpdateMetaTwelve(_))
    }

    pub fn is_trade_ws_trades_update_meta_thirteen(&self) -> bool {
        matches!(self, Self::TradeWsTradesUpdateMetaThirteen(_))
    }

    pub fn as_trade_ws_trades_update_meta_zero(&self) -> Option<&TradeWsTradesUpdateMetaZero> {
        match self {
            Self::TradeWsTradesUpdateMetaZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_trades_update_meta_zero(self) -> Option<TradeWsTradesUpdateMetaZero> {
        match self {
            Self::TradeWsTradesUpdateMetaZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_trades_update_meta_one(&self) -> Option<&TradeWsTradesUpdateMetaOne> {
        match self {
            Self::TradeWsTradesUpdateMetaOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_trades_update_meta_one(self) -> Option<TradeWsTradesUpdateMetaOne> {
        match self {
            Self::TradeWsTradesUpdateMetaOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_trades_update_meta_two(&self) -> Option<&TradeWsTradesUpdateMetaTwo> {
        match self {
            Self::TradeWsTradesUpdateMetaTwo(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_trades_update_meta_two(self) -> Option<TradeWsTradesUpdateMetaTwo> {
        match self {
            Self::TradeWsTradesUpdateMetaTwo(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_trades_update_meta_three(&self) -> Option<&TradeWsTradesUpdateMetaThree> {
        match self {
            Self::TradeWsTradesUpdateMetaThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_trades_update_meta_three(self) -> Option<TradeWsTradesUpdateMetaThree> {
        match self {
            Self::TradeWsTradesUpdateMetaThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_trades_update_meta_four(&self) -> Option<&TradeWsTradesUpdateMetaFour> {
        match self {
            Self::TradeWsTradesUpdateMetaFour(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_trades_update_meta_four(self) -> Option<TradeWsTradesUpdateMetaFour> {
        match self {
            Self::TradeWsTradesUpdateMetaFour(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_trades_update_meta_five(&self) -> Option<&TradeWsTradesUpdateMetaFive> {
        match self {
            Self::TradeWsTradesUpdateMetaFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_trades_update_meta_five(self) -> Option<TradeWsTradesUpdateMetaFive> {
        match self {
            Self::TradeWsTradesUpdateMetaFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_trades_update_meta_six(&self) -> Option<&TradeWsTradesUpdateMetaSix> {
        match self {
            Self::TradeWsTradesUpdateMetaSix(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_trades_update_meta_six(self) -> Option<TradeWsTradesUpdateMetaSix> {
        match self {
            Self::TradeWsTradesUpdateMetaSix(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_trades_update_meta_seven(&self) -> Option<&TradeWsTradesUpdateMetaSeven> {
        match self {
            Self::TradeWsTradesUpdateMetaSeven(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_trades_update_meta_seven(self) -> Option<TradeWsTradesUpdateMetaSeven> {
        match self {
            Self::TradeWsTradesUpdateMetaSeven(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_trades_update_meta_eight(&self) -> Option<&TradeWsTradesUpdateMetaEight> {
        match self {
            Self::TradeWsTradesUpdateMetaEight(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_trades_update_meta_eight(self) -> Option<TradeWsTradesUpdateMetaEight> {
        match self {
            Self::TradeWsTradesUpdateMetaEight(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_trades_update_meta_nine(&self) -> Option<&TradeWsTradesUpdateMetaNine> {
        match self {
            Self::TradeWsTradesUpdateMetaNine(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_trades_update_meta_nine(self) -> Option<TradeWsTradesUpdateMetaNine> {
        match self {
            Self::TradeWsTradesUpdateMetaNine(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_trades_update_meta_ten(&self) -> Option<&TradeWsTradesUpdateMetaTen> {
        match self {
            Self::TradeWsTradesUpdateMetaTen(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_trades_update_meta_ten(self) -> Option<TradeWsTradesUpdateMetaTen> {
        match self {
            Self::TradeWsTradesUpdateMetaTen(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_trades_update_meta_eleven(&self) -> Option<&TradeWsTradesUpdateMetaEleven> {
        match self {
            Self::TradeWsTradesUpdateMetaEleven(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_trades_update_meta_eleven(self) -> Option<TradeWsTradesUpdateMetaEleven> {
        match self {
            Self::TradeWsTradesUpdateMetaEleven(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_trades_update_meta_twelve(&self) -> Option<&TradeWsTradesUpdateMetaTwelve> {
        match self {
            Self::TradeWsTradesUpdateMetaTwelve(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_trades_update_meta_twelve(self) -> Option<TradeWsTradesUpdateMetaTwelve> {
        match self {
            Self::TradeWsTradesUpdateMetaTwelve(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_trades_update_meta_thirteen(
        &self,
    ) -> Option<&TradeWsTradesUpdateMetaThirteen> {
        match self {
            Self::TradeWsTradesUpdateMetaThirteen(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_trades_update_meta_thirteen(
        self,
    ) -> Option<TradeWsTradesUpdateMetaThirteen> {
        match self {
            Self::TradeWsTradesUpdateMetaThirteen(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for TradeWsTradesUpdateMeta {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TradeWsTradesUpdateMetaZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsTradesUpdateMetaOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsTradesUpdateMetaTwo(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsTradesUpdateMetaThree(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsTradesUpdateMetaFour(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsTradesUpdateMetaFive(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsTradesUpdateMetaSix(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsTradesUpdateMetaSeven(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsTradesUpdateMetaEight(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsTradesUpdateMetaNine(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsTradesUpdateMetaTen(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsTradesUpdateMetaEleven(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsTradesUpdateMetaTwelve(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsTradesUpdateMetaThirteen(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
