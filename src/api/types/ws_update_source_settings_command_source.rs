pub use crate::prelude::*;

/// Identifies the subscription source being replaced. This command must use `settings`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceSettingsCommandSource {
    #[serde(rename = "settings")]
    Settings,
}
impl fmt::Display for WsUpdateSourceSettingsCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Settings => "settings",
        };
        write!(f, "{}", s)
    }
}
