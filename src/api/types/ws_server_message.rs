pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum WsServerMessage {
    #[serde(rename = "subscribed")]
    #[non_exhaustive]
    Subscribed {
        #[serde(rename = "subId")]
        #[serde(default)]
        sub_id: String,
        #[serde(default)]
        topic: String,
    },

    #[serde(rename = "unsubscribed")]
    #[non_exhaustive]
    Unsubscribed {
        #[serde(rename = "subId")]
        #[serde(default)]
        sub_id: String,
    },

    #[serde(rename = "auth_success")]
    #[non_exhaustive]
    AuthSuccess {
        #[serde(rename = "userId")]
        #[serde(default)]
        user_id: String,
    },

    #[serde(rename = "auth_error")]
    #[non_exhaustive]
    AuthError {
        #[serde(default)]
        message: String,
    },

    #[serde(rename = "error")]
    #[non_exhaustive]
    Error {
        #[serde(default)]
        message: String,
    },

    #[serde(rename = "pong")]
    #[non_exhaustive]
    Pong {},

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl WsServerMessage {
    pub fn subscribed(sub_id: String, topic: String) -> Self {
        Self::Subscribed { sub_id, topic }
    }

    pub fn unsubscribed(sub_id: String) -> Self {
        Self::Unsubscribed { sub_id }
    }

    pub fn auth_success(user_id: String) -> Self {
        Self::AuthSuccess { user_id }
    }

    pub fn auth_error(message: String) -> Self {
        Self::AuthError { message }
    }

    pub fn error(message: String) -> Self {
        Self::Error { message }
    }

    pub fn pong() -> Self {
        Self::Pong {}
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
