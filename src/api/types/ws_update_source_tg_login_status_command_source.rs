pub use crate::prelude::*;

/// Selects the Telegram login-status source to replace.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceTgLoginStatusCommandSource {
    #[serde(rename = "tgLoginStatus")]
    TgLoginStatus,
}
impl fmt::Display for WsUpdateSourceTgLoginStatusCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TgLoginStatus => "tgLoginStatus",
        };
        write!(f, "{}", s)
    }
}
