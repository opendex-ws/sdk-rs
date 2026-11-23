pub use crate::prelude::*;

/// Identifies this frame as a referral-code update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastReferralCodeEventEvent {
    #[serde(rename = "REFERRAL_CODE")]
    ReferralCode,
}
impl fmt::Display for WsBroadcastReferralCodeEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ReferralCode => "REFERRAL_CODE",
        };
        write!(f, "{}", s)
    }
}
