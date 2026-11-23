pub use crate::prelude::*;

/// Identifies this watchlist source as a list source. The value is always `LIST`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WatchlistSourceItemSourceDetailsType {
    #[serde(rename = "LIST")]
    List,
}
impl fmt::Display for WatchlistSourceItemSourceDetailsType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::List => "LIST",
        };
        write!(f, "{}", s)
    }
}
