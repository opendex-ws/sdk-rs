pub use crate::prelude::*;

/// Identifies the source being replaced. This command accepts only `new`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceNewCommandSource {
    #[serde(rename = "new")]
    New,
}
impl fmt::Display for WsUpdateSourceNewCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::New => "new",
        };
        write!(f, "{}", s)
    }
}
