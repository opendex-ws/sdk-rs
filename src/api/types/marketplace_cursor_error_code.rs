pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum MarketplaceCursorErrorCode {
    #[serde(rename = "CURSOR_INVALIDATED")]
    CursorInvalidated,
}
impl fmt::Display for MarketplaceCursorErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::CursorInvalidated => "CURSOR_INVALIDATED",
        };
        write!(f, "{}", s)
    }
}
