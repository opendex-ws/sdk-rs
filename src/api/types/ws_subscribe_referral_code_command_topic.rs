pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeReferralCodeCommandTopic {
    #[serde(rename = "referral:code")]
    ReferralCode,
}
impl fmt::Display for WsSubscribeReferralCodeCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ReferralCode => "referral:code",
        };
        write!(f, "{}", s)
    }
}
