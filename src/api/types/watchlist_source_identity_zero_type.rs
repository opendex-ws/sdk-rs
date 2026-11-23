pub use crate::prelude::*;

/// Identifies this object as a custom integration source; always `INTEGRATION`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WatchlistSourceIdentityZeroType {
    #[serde(rename = "INTEGRATION")]
    Integration,
}
impl fmt::Display for WatchlistSourceIdentityZeroType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Integration => "INTEGRATION",
        };
        write!(f, "{}", s)
    }
}
