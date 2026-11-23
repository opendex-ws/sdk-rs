pub use crate::prelude::*;

/// Identifies this message as a pong response. Always `pong`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsPongControlType {
    #[serde(rename = "pong")]
    Pong,
}
impl fmt::Display for WsPongControlType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Pong => "pong",
        };
        write!(f, "{}", s)
    }
}
