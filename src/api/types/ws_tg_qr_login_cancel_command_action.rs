pub use crate::prelude::*;

/// Specifies the operation to perform.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTgQrLoginCancelCommandAction {
    #[serde(rename = "cancel")]
    Cancel,
}
impl fmt::Display for WsTgQrLoginCancelCommandAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Cancel => "cancel",
        };
        write!(f, "{}", s)
    }
}
