pub use crate::prelude::*;

/// Identifies this as a caller source; always `CALLER` in this variant.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WatchlistListTriggerSourceIdType {
    #[serde(rename = "CALLER")]
    Caller,
}
impl fmt::Display for WatchlistListTriggerSourceIdType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Caller => "CALLER",
        };
        write!(f, "{}", s)
    }
}
