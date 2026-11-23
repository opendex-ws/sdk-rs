pub use crate::prelude::*;

/// Identifies the page-subscription source to replace. Set it to `swaps` for this command.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceSwapsCommandSource {
    #[serde(rename = "swaps")]
    Swaps,
}
impl fmt::Display for WsUpdateSourceSwapsCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Swaps => "swaps",
        };
        write!(f, "{}", s)
    }
}
