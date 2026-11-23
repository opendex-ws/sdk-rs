pub use crate::prelude::*;

/// Page-source path to replace; An invalid or incompatible source returns `error` instead of `source_updated`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceSafetyCommandSource {
    #[serde(rename = "safety")]
    Safety,
}
impl fmt::Display for WsUpdateSourceSafetyCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Safety => "safety",
        };
        write!(f, "{}", s)
    }
}
