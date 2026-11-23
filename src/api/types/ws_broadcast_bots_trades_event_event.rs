pub use crate::prelude::*;

/// Event discriminator for this WebSocket frame; always `BOTS_TRADES`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastBotsTradesEventEvent {
    #[serde(rename = "BOTS_TRADES")]
    BotsTrades,
}
impl fmt::Display for WsBroadcastBotsTradesEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BotsTrades => "BOTS_TRADES",
        };
        write!(f, "{}", s)
    }
}
