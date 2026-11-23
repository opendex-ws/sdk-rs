pub use crate::prelude::*;

/// Identifies this item as a custom integration source; always `INTEGRATION`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WatchlistSourceItemZeroType {
    #[serde(rename = "INTEGRATION")]
    Integration,
}
impl fmt::Display for WatchlistSourceItemZeroType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Integration => "INTEGRATION",
        };
        write!(f, "{}", s)
    }
}
