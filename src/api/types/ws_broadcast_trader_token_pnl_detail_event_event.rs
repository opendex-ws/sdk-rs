pub use crate::prelude::*;

/// Event discriminator, always `TRADER_TOKEN_PNL_DETAIL` for this frame type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTraderTokenPnlDetailEventEvent {
    #[serde(rename = "TRADER_TOKEN_PNL_DETAIL")]
    TraderTokenPnlDetail,
}
impl fmt::Display for WsBroadcastTraderTokenPnlDetailEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TraderTokenPnlDetail => "TRADER_TOKEN_PNL_DETAIL",
        };
        write!(f, "{}", s)
    }
}
