pub use crate::prelude::*;

/// Identifies this as a Telegram QR login command; set to `tg_qr_login`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTgQrLoginStartCommandType {
    #[serde(rename = "tg_qr_login")]
    TgQrLogin,
}
impl fmt::Display for WsTgQrLoginStartCommandType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TgQrLogin => "tg_qr_login",
        };
        write!(f, "{}", s)
    }
}
