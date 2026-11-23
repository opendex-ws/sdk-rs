pub use crate::prelude::*;

/// Identifies the source being replaced.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceGraduatingCommandSource {
    #[serde(rename = "graduating")]
    Graduating,
}
impl fmt::Display for WsUpdateSourceGraduatingCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Graduating => "graduating",
        };
        write!(f, "{}", s)
    }
}
