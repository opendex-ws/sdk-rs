pub use crate::prelude::*;

/// Event type. Always `new_qr`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QrLoginNewQrEventEventType {
    #[serde(rename = "new_qr")]
    NewQr,
}
impl fmt::Display for QrLoginNewQrEventEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::NewQr => "new_qr",
        };
        write!(f, "{}", s)
    }
}
