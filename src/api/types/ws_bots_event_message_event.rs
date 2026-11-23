pub use crate::prelude::*;

/// Event type. Always `BOTS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBotsEventMessageEvent {
    #[serde(rename = "BOTS")]
    Bots,
}
impl fmt::Display for WsBotsEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Bots => "BOTS",
        };
        write!(f, "{}", s)
    }
}
