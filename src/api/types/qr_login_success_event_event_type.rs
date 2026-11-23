pub use crate::prelude::*;

/// Event type discriminator. Always `success` for this event.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QrLoginSuccessEventEventType {
    #[serde(rename = "success")]
    Success,
}
impl fmt::Display for QrLoginSuccessEventEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Success => "success",
        };
        write!(f, "{}", s)
    }
}
