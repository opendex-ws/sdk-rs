pub use crate::prelude::*;

/// Send exactly `referral:commissions_summary`. This authenticated topic provides live referral commission summary updates.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeReferralCommissionsSummaryCommandTopic {
    #[serde(rename = "referral:commissions_summary")]
    ReferralCommissionsSummary,
}
impl fmt::Display for WsSubscribeReferralCommissionsSummaryCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ReferralCommissionsSummary => "referral:commissions_summary",
        };
        write!(f, "{}", s)
    }
}
