pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWatchlistIntegrationsCommandTopic {
    #[serde(rename = "watchlist:integrations")]
    WatchlistIntegrations,
}
impl fmt::Display for WsSubscribeWatchlistIntegrationsCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistIntegrations => "watchlist:integrations",
        };
        write!(f, "{}", s)
    }
}
