pub use crate::prelude::*;

/// Identifies this object as a caller source; always `CALLER`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WatchlistSourceIdentityOneType {
    #[serde(rename = "CALLER")]
    Caller,
}
impl fmt::Display for WatchlistSourceIdentityOneType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Caller => "CALLER",
        };
        write!(f, "{}", s)
    }
}
