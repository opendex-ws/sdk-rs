pub use crate::prelude::*;

/// WebSocket command discriminator; set this value to `update_source`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceCallsCommandType {
    #[serde(rename = "update_source")]
    UpdateSource,
}
impl fmt::Display for WsUpdateSourceCallsCommandType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UpdateSource => "update_source",
        };
        write!(f, "{}", s)
    }
}
