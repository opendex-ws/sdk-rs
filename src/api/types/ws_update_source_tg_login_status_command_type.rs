pub use crate::prelude::*;

/// Identifies this WebSocket message as a source-update command.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceTgLoginStatusCommandType {
    #[serde(rename = "update_source")]
    UpdateSource,
}
impl fmt::Display for WsUpdateSourceTgLoginStatusCommandType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UpdateSource => "update_source",
        };
        write!(f, "{}", s)
    }
}
