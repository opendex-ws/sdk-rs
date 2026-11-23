pub use crate::prelude::*;

/// Control message type; always `unsubscribed`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUnsubscribedControlType {
    #[serde(rename = "unsubscribed")]
    Unsubscribed,
}
impl fmt::Display for WsUnsubscribedControlType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Unsubscribed => "unsubscribed",
        };
        write!(f, "{}", s)
    }
}
