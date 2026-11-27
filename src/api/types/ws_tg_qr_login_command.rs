pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "action")]
#[non_exhaustive]
pub enum WsTgQrLoginCommand {
        #[serde(rename = "start")]
        #[non_exhaustive]
        Start {
            #[serde(rename = "sessionId")]
            session_id: String,
            r#type: WsTgQrLoginStartCommandType,
        },

        #[serde(rename = "complete")]
        #[non_exhaustive]
        Complete {
            password: String,
            #[serde(rename = "sessionId")]
            session_id: String,
            r#type: WsTgQrLoginCompleteCommandType,
        },

        #[serde(rename = "cancel")]
        #[non_exhaustive]
        Cancel {
            #[serde(rename = "sessionId")]
            session_id: String,
            r#type: WsTgQrLoginCancelCommandType,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl WsTgQrLoginCommand {
    pub fn start(session_id: String, r#type: WsTgQrLoginStartCommandType) -> Self {
        Self::Start { session_id, r#type }
    }

    pub fn complete(password: String, session_id: String, r#type: WsTgQrLoginCompleteCommandType) -> Self {
        Self::Complete { password, session_id, r#type }
    }

    pub fn cancel(session_id: String, r#type: WsTgQrLoginCancelCommandType) -> Self {
        Self::Cancel { session_id, r#type }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}

