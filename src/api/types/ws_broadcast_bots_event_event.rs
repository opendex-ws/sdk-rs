pub use crate::prelude::*;

/// Event discriminator for this WebSocket frame. Always `BOTS`; use it to route the message.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastBotsEventEvent {
    #[serde(rename = "BOTS")]
    Bots,
}
impl fmt::Display for WsBroadcastBotsEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Bots => "BOTS",
        };
        write!(f, "{}", s)
    }
}
