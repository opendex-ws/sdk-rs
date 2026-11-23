pub use crate::prelude::*;

/// Message discriminator.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsPingCommandType {
    #[serde(rename = "ping")]
    Ping,
}
impl fmt::Display for WsPingCommandType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Ping => "ping",
        };
        write!(f, "{}", s)
    }
}
