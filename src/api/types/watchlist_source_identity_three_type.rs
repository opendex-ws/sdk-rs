pub use crate::prelude::*;

/// Identifies this object as a list source; always `LIST`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WatchlistSourceIdentityThreeType {
    #[serde(rename = "LIST")]
    List,
}
impl fmt::Display for WatchlistSourceIdentityThreeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::List => "LIST",
        };
        write!(f, "{}", s)
    }
}
