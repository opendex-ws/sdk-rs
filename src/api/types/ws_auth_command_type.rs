pub use crate::prelude::*;

/// Authentication command discriminator. Always set this field to `auth`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsAuthCommandType {
    #[serde(rename = "auth")]
    Auth,
}
impl fmt::Display for WsAuthCommandType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Auth => "auth",
        };
        write!(f, "{}", s)
    }
}
