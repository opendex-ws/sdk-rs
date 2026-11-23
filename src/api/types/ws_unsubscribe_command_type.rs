pub use crate::prelude::*;

/// Command type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUnsubscribeCommandType {
    #[serde(rename = "unsubscribe")]
    Unsubscribe,
}
impl fmt::Display for WsUnsubscribeCommandType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Unsubscribe => "unsubscribe",
        };
        write!(f, "{}", s)
    }
}
