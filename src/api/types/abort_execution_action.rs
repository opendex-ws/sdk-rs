pub use crate::prelude::*;

/// Action discriminator for an abort request. This value is always `ABORT`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AbortExecutionAction {
    #[serde(rename = "ABORT")]
    Abort,
}
impl fmt::Display for AbortExecutionAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Abort => "ABORT",
        };
        write!(f, "{}", s)
    }
}
