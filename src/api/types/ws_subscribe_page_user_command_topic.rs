pub use crate::prelude::*;

/// Subscription topic for live updates to the authenticated user page, including user profile, wallet, favourites, settings, referral code, and commissions summary. The connection must be authenticated or the subscription is rejected.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribePageUserCommandTopic {
    #[serde(rename = "page:user")]
    PageUser,
}
impl fmt::Display for WsSubscribePageUserCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PageUser => "page:user",
        };
        write!(f, "{}", s)
    }
}
