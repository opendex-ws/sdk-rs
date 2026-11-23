pub use crate::prelude::*;

/// Event type. Always `BOTS_TRADES`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBotsTradesEventMessageEvent {
    #[serde(rename = "BOTS_TRADES")]
    BotsTrades,
}
impl fmt::Display for WsBotsTradesEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BotsTrades => "BOTS_TRADES",
        };
        write!(f, "{}", s)
    }
}
