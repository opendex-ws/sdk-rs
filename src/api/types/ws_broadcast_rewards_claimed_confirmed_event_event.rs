pub use crate::prelude::*;

/// Always `REWARDS_CLAIMED_CONFIRMED`, identifying this frame type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastRewardsClaimedConfirmedEventEvent {
    #[serde(rename = "REWARDS_CLAIMED_CONFIRMED")]
    RewardsClaimedConfirmed,
}
impl fmt::Display for WsBroadcastRewardsClaimedConfirmedEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::RewardsClaimedConfirmed => "REWARDS_CLAIMED_CONFIRMED",
        };
        write!(f, "{}", s)
    }
}
