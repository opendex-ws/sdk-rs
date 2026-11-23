pub use crate::prelude::*;

/// Identifies this as a custom integration source; always `INTEGRATION` in this variant.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WatchlistListTriggerSourceZeroType {
    #[serde(rename = "INTEGRATION")]
    Integration,
}
impl fmt::Display for WatchlistListTriggerSourceZeroType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Integration => "INTEGRATION",
        };
        write!(f, "{}", s)
    }
}
