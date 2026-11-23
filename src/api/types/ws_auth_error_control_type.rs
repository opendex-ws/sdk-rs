pub use crate::prelude::*;

/// Authentication-failure discriminator. Always `auth_error`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsAuthErrorControlType {
    #[serde(rename = "auth_error")]
    AuthError,
}
impl fmt::Display for WsAuthErrorControlType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::AuthError => "auth_error",
        };
        write!(f, "{}", s)
    }
}
