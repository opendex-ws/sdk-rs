pub use crate::prelude::*;

/// Event discriminator for a token swap frame; always `TOKEN_SWAPS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTokenSwapsEventEvent {
    #[serde(rename = "TOKEN_SWAPS")]
    TokenSwaps,
}
impl fmt::Display for WsBroadcastTokenSwapsEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenSwaps => "TOKEN_SWAPS",
        };
        write!(f, "{}", s)
    }
}
