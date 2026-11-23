pub use crate::prelude::*;

/// Identifies the source being replaced. This command accepts only `referralCode`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceReferralCodeCommandSource {
    #[serde(rename = "referralCode")]
    ReferralCode,
}
impl fmt::Display for WsUpdateSourceReferralCodeCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ReferralCode => "referralCode",
        };
        write!(f, "{}", s)
    }
}
