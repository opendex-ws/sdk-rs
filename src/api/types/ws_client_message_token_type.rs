pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsClientMessageTokenType {
    #[serde(rename = "auth")]
    Auth,
}
impl fmt::Display for WsClientMessageTokenType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Auth => "auth",
        };
        write!(f, "{}", s)
    }
}
