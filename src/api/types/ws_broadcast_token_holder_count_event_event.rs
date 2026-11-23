pub use crate::prelude::*;

/// Identifies this frame as a token holder-count snapshot.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTokenHolderCountEventEvent {
    #[serde(rename = "TOKEN_HOLDER_COUNT")]
    TokenHolderCount,
}
impl fmt::Display for WsBroadcastTokenHolderCountEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenHolderCount => "TOKEN_HOLDER_COUNT",
        };
        write!(f, "{}", s)
    }
}
