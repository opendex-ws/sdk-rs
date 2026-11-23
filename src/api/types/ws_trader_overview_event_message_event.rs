pub use crate::prelude::*;

/// Event type. Always `TRADER_OVERVIEW`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTraderOverviewEventMessageEvent {
    #[serde(rename = "TRADER_OVERVIEW")]
    TraderOverview,
}
impl fmt::Display for WsTraderOverviewEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TraderOverview => "TRADER_OVERVIEW",
        };
        write!(f, "{}", s)
    }
}
