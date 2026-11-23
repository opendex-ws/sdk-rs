pub use crate::prelude::*;

/// Identifies this as a Telegram QR login command.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTgQrLoginCancelCommandType {
    #[serde(rename = "tg_qr_login")]
    TgQrLogin,
}
impl fmt::Display for WsTgQrLoginCancelCommandType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TgQrLogin => "tg_qr_login",
        };
        write!(f, "{}", s)
    }
}
