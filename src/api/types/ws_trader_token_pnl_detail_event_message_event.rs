pub use crate::prelude::*;

/// Event type. Always `TRADER_TOKEN_PNL_DETAIL`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTraderTokenPnlDetailEventMessageEvent {
    #[serde(rename = "TRADER_TOKEN_PNL_DETAIL")]
    TraderTokenPnlDetail,
}
impl fmt::Display for WsTraderTokenPnlDetailEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TraderTokenPnlDetail => "TRADER_TOKEN_PNL_DETAIL",
        };
        write!(f, "{}", s)
    }
}
