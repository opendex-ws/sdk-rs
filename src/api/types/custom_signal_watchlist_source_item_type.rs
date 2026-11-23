pub use crate::prelude::*;

/// Identifies a caller from a custom integration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CustomSignalWatchlistSourceItemType {
    #[serde(rename = "INTEGRATION")]
    Integration,
}
impl fmt::Display for CustomSignalWatchlistSourceItemType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Integration => "INTEGRATION",
        };
        write!(f, "{}", s)
    }
}
