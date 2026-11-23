pub use crate::prelude::*;

/// Source being replaced.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceGraduatedCommandSource {
    #[serde(rename = "graduated")]
    Graduated,
}
impl fmt::Display for WsUpdateSourceGraduatedCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Graduated => "graduated",
        };
        write!(f, "{}", s)
    }
}
