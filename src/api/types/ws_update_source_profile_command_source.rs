pub use crate::prelude::*;

/// Identifies the source being replaced.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceProfileCommandSource {
    #[serde(rename = "profile")]
    Profile,
}
impl fmt::Display for WsUpdateSourceProfileCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Profile => "profile",
        };
        write!(f, "{}", s)
    }
}
