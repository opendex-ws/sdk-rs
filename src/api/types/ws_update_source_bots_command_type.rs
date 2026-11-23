pub use crate::prelude::*;

/// Set this field to the literal string `update_source`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceBotsCommandType {
    #[serde(rename = "update_source")]
    UpdateSource,
}
impl fmt::Display for WsUpdateSourceBotsCommandType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UpdateSource => "update_source",
        };
        write!(f, "{}", s)
    }
}
