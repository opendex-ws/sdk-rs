pub use crate::prelude::*;

/// Command type for replacing a subscription source.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceHoldersCommandType {
    #[serde(rename = "update_source")]
    UpdateSource,
}
impl fmt::Display for WsUpdateSourceHoldersCommandType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UpdateSource => "update_source",
        };
        write!(f, "{}", s)
    }
}
