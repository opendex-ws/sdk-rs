pub use crate::prelude::*;

/// Identifies this message as a successful unauthentication acknowledgement; always `unauth_success`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUnauthSuccessControlType {
    #[serde(rename = "unauth_success")]
    UnauthSuccess,
}
impl fmt::Display for WsUnauthSuccessControlType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UnauthSuccess => "unauth_success",
        };
        write!(f, "{}", s)
    }
}
