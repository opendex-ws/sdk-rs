pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "action")]
#[non_exhaustive]
pub enum WsTgQrLoginCommand {
    #[serde(rename = "start")]
    #[non_exhaustive]
    Start {
        #[serde(rename = "sessionId")]
        #[serde(default)]
        session_id: String,
    },

    #[serde(rename = "complete")]
    #[non_exhaustive]
    Complete {
        #[serde(default)]
        password: String,
        #[serde(rename = "sessionId")]
        #[serde(default)]
        session_id: String,
    },

    #[serde(rename = "cancel")]
    #[non_exhaustive]
    Cancel {
        #[serde(rename = "sessionId")]
        #[serde(default)]
        session_id: String,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl WsTgQrLoginCommand {
    pub fn start(session_id: String) -> Self {
        Self::Start { session_id }
    }

    pub fn complete(password: String, session_id: String) -> Self {
        Self::Complete {
            password,
            session_id,
        }
    }

    pub fn cancel(session_id: String) -> Self {
        Self::Cancel { session_id }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
