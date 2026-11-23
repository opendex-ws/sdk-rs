pub use crate::prelude::*;

/// Identifies this frame as a Telegram QR-login update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastUserTgQrLoginEventEvent {
    #[serde(rename = "USER_TG_QR_LOGIN")]
    UserTgQrLogin,
}
impl fmt::Display for WsBroadcastUserTgQrLoginEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserTgQrLogin => "USER_TG_QR_LOGIN",
        };
        write!(f, "{}", s)
    }
}
