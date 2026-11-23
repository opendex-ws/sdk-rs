pub use crate::prelude::*;

/// Identifies a successful subscription acknowledgement. Always "subscribed".
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribedControlType {
    #[serde(rename = "subscribed")]
    Subscribed,
}
impl fmt::Display for WsSubscribedControlType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Subscribed => "subscribed",
        };
        write!(f, "{}", s)
    }
}
