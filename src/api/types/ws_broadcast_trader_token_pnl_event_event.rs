pub use crate::prelude::*;

/// Identifies this frame as a trader token PnL update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTraderTokenPnlEventEvent {
    #[serde(rename = "TRADER_TOKEN_PNL")]
    TraderTokenPnl,
}
impl fmt::Display for WsBroadcastTraderTokenPnlEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TraderTokenPnl => "TRADER_TOKEN_PNL",
        };
        write!(f, "{}", s)
    }
}
