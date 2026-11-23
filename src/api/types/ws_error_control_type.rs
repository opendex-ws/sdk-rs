pub use crate::prelude::*;

/// Message discriminator. This error frame always has the value `error`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsErrorControlType {
    #[serde(rename = "error")]
    Error,
}
impl fmt::Display for WsErrorControlType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Error => "error",
        };
        write!(f, "{}", s)
    }
}
