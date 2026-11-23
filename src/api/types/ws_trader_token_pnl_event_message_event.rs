pub use crate::prelude::*;

/// Event type. Always `TRADER_TOKEN_PNL`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTraderTokenPnlEventMessageEvent {
    #[serde(rename = "TRADER_TOKEN_PNL")]
    TraderTokenPnl,
}
impl fmt::Display for WsTraderTokenPnlEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TraderTokenPnl => "TRADER_TOKEN_PNL",
        };
        write!(f, "{}", s)
    }
}
