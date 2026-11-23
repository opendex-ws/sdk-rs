pub use crate::prelude::*;

/// Subscription topic. Use `watchlist:tg_login_status` for the authenticated user's Telegram login-status updates.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWatchlistTgLoginStatusCommandTopic {
    #[serde(rename = "watchlist:tg_login_status")]
    WatchlistTgLoginStatus,
}
impl fmt::Display for WsSubscribeWatchlistTgLoginStatusCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistTgLoginStatus => "watchlist:tg_login_status",
        };
        write!(f, "{}", s)
    }
}
