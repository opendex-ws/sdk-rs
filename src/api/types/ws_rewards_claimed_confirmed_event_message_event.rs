pub use crate::prelude::*;

/// Event type. Always `REWARDS_CLAIMED_CONFIRMED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsRewardsClaimedConfirmedEventMessageEvent {
    #[serde(rename = "REWARDS_CLAIMED_CONFIRMED")]
    RewardsClaimedConfirmed,
}
impl fmt::Display for WsRewardsClaimedConfirmedEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::RewardsClaimedConfirmed => "REWARDS_CLAIMED_CONFIRMED",
        };
        write!(f, "{}", s)
    }
}
