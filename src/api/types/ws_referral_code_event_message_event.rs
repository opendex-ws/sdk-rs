pub use crate::prelude::*;

/// Event type. Always `REFERRAL_CODE`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsReferralCodeEventMessageEvent {
    #[serde(rename = "REFERRAL_CODE")]
    ReferralCode,
}
impl fmt::Display for WsReferralCodeEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ReferralCode => "REFERRAL_CODE",
        };
        write!(f, "{}", s)
    }
}
