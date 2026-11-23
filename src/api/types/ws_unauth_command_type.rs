pub use crate::prelude::*;

/// Set this value to `unauth` to clear authentication for the WebSocket connection. Authentication-required subscriptions are removed, and the server returns `unauth_success` on success or an error response if clearing authentication fails.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUnauthCommandType {
    #[serde(rename = "unauth")]
    Unauth,
}
impl fmt::Display for WsUnauthCommandType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Unauth => "unauth",
        };
        write!(f, "{}", s)
    }
}
