pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsClientMessageThreeType {
    #[serde(rename = "tg_qr_login")]
    TgQrLogin,
}
impl fmt::Display for WsClientMessageThreeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TgQrLogin => "tg_qr_login",
        };
        write!(f, "{}", s)
    }
}
