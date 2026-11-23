pub use crate::prelude::*;

/// Identifies the page source being replaced; for this command, use exactly `sources.wallets`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceSourcesWalletsCommandSource {
    #[serde(rename = "sources.wallets")]
    SourcesWallets,
}
impl fmt::Display for WsUpdateSourceSourcesWalletsCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SourcesWallets => "sources.wallets",
        };
        write!(f, "{}", s)
    }
}
