pub use crate::prelude::*;

/// Identifies the source binding to replace.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceWalletsCommandSource {
    #[serde(rename = "wallets")]
    Wallets,
}
impl fmt::Display for WsUpdateSourceWalletsCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Wallets => "wallets",
        };
        write!(f, "{}", s)
    }
}
