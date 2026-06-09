pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsClientMessageFourType {
    #[serde(rename = "ping")]
    Ping,
}
impl fmt::Display for WsClientMessageFourType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Ping => "ping",
        };
        write!(f, "{}", s)
    }
}
