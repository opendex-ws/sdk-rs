pub use crate::prelude::*;

/// Authentication-success message discriminator; always `auth_success`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsAuthSuccessControlType {
    #[serde(rename = "auth_success")]
    AuthSuccess,
}
impl fmt::Display for WsAuthSuccessControlType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::AuthSuccess => "auth_success",
        };
        write!(f, "{}", s)
    }
}
