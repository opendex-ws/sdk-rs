pub use crate::prelude::*;

/// Event type. Always `REFERRAL_COMMISSIONS_SUMMARY`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsReferralCommissionsSummaryEventMessageEvent {
    #[serde(rename = "REFERRAL_COMMISSIONS_SUMMARY")]
    ReferralCommissionsSummary,
}
impl fmt::Display for WsReferralCommissionsSummaryEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ReferralCommissionsSummary => "REFERRAL_COMMISSIONS_SUMMARY",
        };
        write!(f, "{}", s)
    }
}
