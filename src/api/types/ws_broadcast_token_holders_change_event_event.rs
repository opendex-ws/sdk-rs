pub use crate::prelude::*;

/// Fixed event name `TOKEN_HOLDERS_CHANGE`, used to route the frame as a holder-distribution update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTokenHoldersChangeEventEvent {
    #[serde(rename = "TOKEN_HOLDERS_CHANGE")]
    TokenHoldersChange,
}
impl fmt::Display for WsBroadcastTokenHoldersChangeEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenHoldersChange => "TOKEN_HOLDERS_CHANGE",
        };
        write!(f, "{}", s)
    }
}
