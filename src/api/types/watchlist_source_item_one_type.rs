pub use crate::prelude::*;

/// Identifies this item as a `CALLER` source.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WatchlistSourceItemOneType {
    #[serde(rename = "CALLER")]
    Caller,
}
impl fmt::Display for WatchlistSourceItemOneType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Caller => "CALLER",
        };
        write!(f, "{}", s)
    }
}
