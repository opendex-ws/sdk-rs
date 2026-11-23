pub use crate::prelude::*;

/// Trade completion status. Always returns `COMPLETED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CompletedTradeStatus {
    #[serde(rename = "COMPLETED")]
    Completed,
}
impl fmt::Display for CompletedTradeStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Completed => "COMPLETED",
        };
        write!(f, "{}", s)
    }
}
