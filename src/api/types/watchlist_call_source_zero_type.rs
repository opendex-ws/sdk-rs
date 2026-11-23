pub use crate::prelude::*;

/// Indicates that a custom integration generated the call. This value is `INTEGRATION`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WatchlistCallSourceZeroType {
    #[serde(rename = "INTEGRATION")]
    Integration,
}
impl fmt::Display for WatchlistCallSourceZeroType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Integration => "INTEGRATION",
        };
        write!(f, "{}", s)
    }
}
