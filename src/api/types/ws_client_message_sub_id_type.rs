pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsClientMessageSubIdType {
    #[serde(rename = "unsubscribe")]
    Unsubscribe,
}
impl fmt::Display for WsClientMessageSubIdType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Unsubscribe => "unsubscribe",
        };
        write!(f, "{}", s)
    }
}
