pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum TradeWsUpdateMeta {
    TradeWsUpdateMetaZero(TradeWsUpdateMetaZero),

    TradeWsUpdateMetaOne(TradeWsUpdateMetaOne),

    TradeWsUpdateMetaTwo(TradeWsUpdateMetaTwo),

    TradeWsUpdateMetaThree(TradeWsUpdateMetaThree),

    TradeWsUpdateMetaFour(TradeWsUpdateMetaFour),

    TradeWsUpdateMetaFive(TradeWsUpdateMetaFive),

    TradeWsUpdateMetaSix(TradeWsUpdateMetaSix),

    TradeWsUpdateMetaSeven(TradeWsUpdateMetaSeven),

    TradeWsUpdateMetaEight(TradeWsUpdateMetaEight),

    TradeWsUpdateMetaNine(TradeWsUpdateMetaNine),

    TradeWsUpdateMetaTen(TradeWsUpdateMetaTen),

    TradeWsUpdateMetaEleven(TradeWsUpdateMetaEleven),

    TradeWsUpdateMetaTwelve(TradeWsUpdateMetaTwelve),

    TradeWsUpdateMetaThirteen(TradeWsUpdateMetaThirteen),

    TradeWsUpdateMetaFourteen(TradeWsUpdateMetaFourteen),
}

impl TradeWsUpdateMeta {
    pub fn is_trade_ws_update_meta_zero(&self) -> bool {
        matches!(self, Self::TradeWsUpdateMetaZero(_))
    }

    pub fn is_trade_ws_update_meta_one(&self) -> bool {
        matches!(self, Self::TradeWsUpdateMetaOne(_))
    }

    pub fn is_trade_ws_update_meta_two(&self) -> bool {
        matches!(self, Self::TradeWsUpdateMetaTwo(_))
    }

    pub fn is_trade_ws_update_meta_three(&self) -> bool {
        matches!(self, Self::TradeWsUpdateMetaThree(_))
    }

    pub fn is_trade_ws_update_meta_four(&self) -> bool {
        matches!(self, Self::TradeWsUpdateMetaFour(_))
    }

    pub fn is_trade_ws_update_meta_five(&self) -> bool {
        matches!(self, Self::TradeWsUpdateMetaFive(_))
    }

    pub fn is_trade_ws_update_meta_six(&self) -> bool {
        matches!(self, Self::TradeWsUpdateMetaSix(_))
    }

    pub fn is_trade_ws_update_meta_seven(&self) -> bool {
        matches!(self, Self::TradeWsUpdateMetaSeven(_))
    }

    pub fn is_trade_ws_update_meta_eight(&self) -> bool {
        matches!(self, Self::TradeWsUpdateMetaEight(_))
    }

    pub fn is_trade_ws_update_meta_nine(&self) -> bool {
        matches!(self, Self::TradeWsUpdateMetaNine(_))
    }

    pub fn is_trade_ws_update_meta_ten(&self) -> bool {
        matches!(self, Self::TradeWsUpdateMetaTen(_))
    }

    pub fn is_trade_ws_update_meta_eleven(&self) -> bool {
        matches!(self, Self::TradeWsUpdateMetaEleven(_))
    }

    pub fn is_trade_ws_update_meta_twelve(&self) -> bool {
        matches!(self, Self::TradeWsUpdateMetaTwelve(_))
    }

    pub fn is_trade_ws_update_meta_thirteen(&self) -> bool {
        matches!(self, Self::TradeWsUpdateMetaThirteen(_))
    }

    pub fn is_trade_ws_update_meta_fourteen(&self) -> bool {
        matches!(self, Self::TradeWsUpdateMetaFourteen(_))
    }

    pub fn as_trade_ws_update_meta_zero(&self) -> Option<&TradeWsUpdateMetaZero> {
        match self {
            Self::TradeWsUpdateMetaZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_update_meta_zero(self) -> Option<TradeWsUpdateMetaZero> {
        match self {
            Self::TradeWsUpdateMetaZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_update_meta_one(&self) -> Option<&TradeWsUpdateMetaOne> {
        match self {
            Self::TradeWsUpdateMetaOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_update_meta_one(self) -> Option<TradeWsUpdateMetaOne> {
        match self {
            Self::TradeWsUpdateMetaOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_update_meta_two(&self) -> Option<&TradeWsUpdateMetaTwo> {
        match self {
            Self::TradeWsUpdateMetaTwo(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_update_meta_two(self) -> Option<TradeWsUpdateMetaTwo> {
        match self {
            Self::TradeWsUpdateMetaTwo(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_update_meta_three(&self) -> Option<&TradeWsUpdateMetaThree> {
        match self {
            Self::TradeWsUpdateMetaThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_update_meta_three(self) -> Option<TradeWsUpdateMetaThree> {
        match self {
            Self::TradeWsUpdateMetaThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_update_meta_four(&self) -> Option<&TradeWsUpdateMetaFour> {
        match self {
            Self::TradeWsUpdateMetaFour(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_update_meta_four(self) -> Option<TradeWsUpdateMetaFour> {
        match self {
            Self::TradeWsUpdateMetaFour(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_update_meta_five(&self) -> Option<&TradeWsUpdateMetaFive> {
        match self {
            Self::TradeWsUpdateMetaFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_update_meta_five(self) -> Option<TradeWsUpdateMetaFive> {
        match self {
            Self::TradeWsUpdateMetaFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_update_meta_six(&self) -> Option<&TradeWsUpdateMetaSix> {
        match self {
            Self::TradeWsUpdateMetaSix(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_update_meta_six(self) -> Option<TradeWsUpdateMetaSix> {
        match self {
            Self::TradeWsUpdateMetaSix(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_update_meta_seven(&self) -> Option<&TradeWsUpdateMetaSeven> {
        match self {
            Self::TradeWsUpdateMetaSeven(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_update_meta_seven(self) -> Option<TradeWsUpdateMetaSeven> {
        match self {
            Self::TradeWsUpdateMetaSeven(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_update_meta_eight(&self) -> Option<&TradeWsUpdateMetaEight> {
        match self {
            Self::TradeWsUpdateMetaEight(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_update_meta_eight(self) -> Option<TradeWsUpdateMetaEight> {
        match self {
            Self::TradeWsUpdateMetaEight(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_update_meta_nine(&self) -> Option<&TradeWsUpdateMetaNine> {
        match self {
            Self::TradeWsUpdateMetaNine(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_update_meta_nine(self) -> Option<TradeWsUpdateMetaNine> {
        match self {
            Self::TradeWsUpdateMetaNine(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_update_meta_ten(&self) -> Option<&TradeWsUpdateMetaTen> {
        match self {
            Self::TradeWsUpdateMetaTen(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_update_meta_ten(self) -> Option<TradeWsUpdateMetaTen> {
        match self {
            Self::TradeWsUpdateMetaTen(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_update_meta_eleven(&self) -> Option<&TradeWsUpdateMetaEleven> {
        match self {
            Self::TradeWsUpdateMetaEleven(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_update_meta_eleven(self) -> Option<TradeWsUpdateMetaEleven> {
        match self {
            Self::TradeWsUpdateMetaEleven(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_update_meta_twelve(&self) -> Option<&TradeWsUpdateMetaTwelve> {
        match self {
            Self::TradeWsUpdateMetaTwelve(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_update_meta_twelve(self) -> Option<TradeWsUpdateMetaTwelve> {
        match self {
            Self::TradeWsUpdateMetaTwelve(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_update_meta_thirteen(&self) -> Option<&TradeWsUpdateMetaThirteen> {
        match self {
            Self::TradeWsUpdateMetaThirteen(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_update_meta_thirteen(self) -> Option<TradeWsUpdateMetaThirteen> {
        match self {
            Self::TradeWsUpdateMetaThirteen(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trade_ws_update_meta_fourteen(&self) -> Option<&TradeWsUpdateMetaFourteen> {
        match self {
            Self::TradeWsUpdateMetaFourteen(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trade_ws_update_meta_fourteen(self) -> Option<TradeWsUpdateMetaFourteen> {
        match self {
            Self::TradeWsUpdateMetaFourteen(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for TradeWsUpdateMeta {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TradeWsUpdateMetaZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsUpdateMetaOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsUpdateMetaTwo(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsUpdateMetaThree(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsUpdateMetaFour(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsUpdateMetaFive(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsUpdateMetaSix(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsUpdateMetaSeven(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsUpdateMetaEight(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsUpdateMetaNine(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsUpdateMetaTen(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsUpdateMetaEleven(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsUpdateMetaTwelve(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsUpdateMetaThirteen(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradeWsUpdateMetaFourteen(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
