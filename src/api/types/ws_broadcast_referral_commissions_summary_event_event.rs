pub use crate::prelude::*;

/// Identifies this frame as a referral commission summary broadcast.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastReferralCommissionsSummaryEventEvent {
    #[serde(rename = "REFERRAL_COMMISSIONS_SUMMARY")]
    ReferralCommissionsSummary,
}
impl fmt::Display for WsBroadcastReferralCommissionsSummaryEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ReferralCommissionsSummary => "REFERRAL_COMMISSIONS_SUMMARY",
        };
        write!(f, "{}", s)
    }
}
