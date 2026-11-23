pub use crate::prelude::*;

/// Event type. Always `VENUE_FUNDING_STATUS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsVenueFundingStatusEventMessageEvent {
    #[serde(rename = "VENUE_FUNDING_STATUS")]
    VenueFundingStatus,
}
impl fmt::Display for WsVenueFundingStatusEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::VenueFundingStatus => "VENUE_FUNDING_STATUS",
        };
        write!(f, "{}", s)
    }
}
