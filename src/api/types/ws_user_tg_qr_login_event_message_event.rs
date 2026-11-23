pub use crate::prelude::*;

/// Event type. Always `USER_TG_QR_LOGIN`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUserTgQrLoginEventMessageEvent {
    #[serde(rename = "USER_TG_QR_LOGIN")]
    UserTgQrLogin,
}
impl fmt::Display for WsUserTgQrLoginEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserTgQrLogin => "USER_TG_QR_LOGIN",
        };
        write!(f, "{}", s)
    }
}
