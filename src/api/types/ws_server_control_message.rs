pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum WsServerControlMessage {
    #[serde(rename = "subscribed")]
    #[non_exhaustive]
    Subscribed {
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "sourceFailures")]
        #[serde(skip_serializing_if = "Option::is_none")]
        source_failures: Option<HashMap<String, WsSubscribedControlSourceFailuresValue>>,
        #[serde(rename = "sourceStates")]
        #[serde(skip_serializing_if = "Option::is_none")]
        source_states: Option<WsSubscribedControlSourceStates>,
        #[serde(rename = "subId")]
        sub_id: String,
        topic: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        windows: Option<HashMap<String, WsSubscribedControlWindowsValue>>,
    },

    #[serde(rename = "source_updated")]
    #[non_exhaustive]
    SourceUpdated {
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        source: String,
        state: WsSourceUpdatedControlState,
        #[serde(rename = "subId")]
        sub_id: String,
    },

    #[serde(rename = "params_updated")]
    #[non_exhaustive]
    ParamsUpdated {
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        windows: Option<HashMap<String, WsParamsUpdatedControlWindowsValue>>,
    },

    #[serde(rename = "unsubscribed")]
    #[non_exhaustive]
    Unsubscribed {
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
    },

    #[serde(rename = "auth_success")]
    #[non_exhaustive]
    AuthSuccess {
        #[serde(rename = "userId")]
        user_id: String,
    },

    #[serde(rename = "auth_error")]
    #[non_exhaustive]
    AuthError { message: String },

    #[serde(rename = "unauth_success")]
    #[non_exhaustive]
    UnauthSuccess {
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
    },

    #[serde(rename = "error")]
    #[non_exhaustive]
    Error {
        message: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        reason: Option<WsErrorControlReason>,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
    },

    #[serde(rename = "pong")]
    #[non_exhaustive]
    Pong {
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "serverTimestampMs")]
        server_timestamp_ms: i64,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl WsServerControlMessage {
    pub fn subscribed(sub_id: String, topic: String) -> Self {
        Self::Subscribed {
            request_id: None,
            source_failures: None,
            source_states: None,
            sub_id,
            topic,
            windows: None,
        }
    }

    pub fn source_updated(
        source: String,
        state: WsSourceUpdatedControlState,
        sub_id: String,
    ) -> Self {
        Self::SourceUpdated {
            request_id: None,
            source,
            state,
            sub_id,
        }
    }

    pub fn params_updated(sub_id: String) -> Self {
        Self::ParamsUpdated {
            request_id: None,
            sub_id,
            windows: None,
        }
    }

    pub fn unsubscribed(sub_id: String) -> Self {
        Self::Unsubscribed {
            request_id: None,
            sub_id,
        }
    }

    pub fn auth_success(user_id: String) -> Self {
        Self::AuthSuccess { user_id }
    }

    pub fn auth_error(message: String) -> Self {
        Self::AuthError { message }
    }

    pub fn unauth_success() -> Self {
        Self::UnauthSuccess { request_id: None }
    }

    pub fn error(message: String) -> Self {
        Self::Error {
            message,
            reason: None,
            request_id: None,
        }
    }

    pub fn pong(server_timestamp_ms: i64) -> Self {
        Self::Pong {
            request_id: None,
            server_timestamp_ms,
        }
    }

    pub fn subscribed_with_request_id(
        request_id: String,
        source_failures: Option<HashMap<String, WsSubscribedControlSourceFailuresValue>>,
        source_states: Option<WsSubscribedControlSourceStates>,
        sub_id: String,
        topic: String,
        windows: Option<HashMap<String, WsSubscribedControlWindowsValue>>,
    ) -> Self {
        Self::Subscribed {
            request_id: Some(request_id),
            source_failures,
            source_states,
            sub_id,
            topic,
            windows,
        }
    }

    pub fn subscribed_with_source_failures(
        request_id: Option<String>,
        source_failures: HashMap<String, WsSubscribedControlSourceFailuresValue>,
        source_states: Option<WsSubscribedControlSourceStates>,
        sub_id: String,
        topic: String,
        windows: Option<HashMap<String, WsSubscribedControlWindowsValue>>,
    ) -> Self {
        Self::Subscribed {
            request_id,
            source_failures: Some(source_failures),
            source_states,
            sub_id,
            topic,
            windows,
        }
    }

    pub fn subscribed_with_source_states(
        request_id: Option<String>,
        source_failures: Option<HashMap<String, WsSubscribedControlSourceFailuresValue>>,
        source_states: WsSubscribedControlSourceStates,
        sub_id: String,
        topic: String,
        windows: Option<HashMap<String, WsSubscribedControlWindowsValue>>,
    ) -> Self {
        Self::Subscribed {
            request_id,
            source_failures,
            source_states: Some(source_states),
            sub_id,
            topic,
            windows,
        }
    }

    pub fn subscribed_with_windows(
        request_id: Option<String>,
        source_failures: Option<HashMap<String, WsSubscribedControlSourceFailuresValue>>,
        source_states: Option<WsSubscribedControlSourceStates>,
        sub_id: String,
        topic: String,
        windows: HashMap<String, WsSubscribedControlWindowsValue>,
    ) -> Self {
        Self::Subscribed {
            request_id,
            source_failures,
            source_states,
            sub_id,
            topic,
            windows: Some(windows),
        }
    }

    pub fn source_updated_with_request_id(
        request_id: String,
        source: String,
        state: WsSourceUpdatedControlState,
        sub_id: String,
    ) -> Self {
        Self::SourceUpdated {
            request_id: Some(request_id),
            source,
            state,
            sub_id,
        }
    }

    pub fn params_updated_with_request_id(
        request_id: String,
        sub_id: String,
        windows: Option<HashMap<String, WsParamsUpdatedControlWindowsValue>>,
    ) -> Self {
        Self::ParamsUpdated {
            request_id: Some(request_id),
            sub_id,
            windows,
        }
    }

    pub fn params_updated_with_windows(
        request_id: Option<String>,
        sub_id: String,
        windows: HashMap<String, WsParamsUpdatedControlWindowsValue>,
    ) -> Self {
        Self::ParamsUpdated {
            request_id,
            sub_id,
            windows: Some(windows),
        }
    }

    pub fn unsubscribed_with_request_id(request_id: String, sub_id: String) -> Self {
        Self::Unsubscribed {
            request_id: Some(request_id),
            sub_id,
        }
    }

    pub fn unauth_success_with_request_id(request_id: String) -> Self {
        Self::UnauthSuccess {
            request_id: Some(request_id),
        }
    }

    pub fn error_with_reason(
        message: String,
        reason: WsErrorControlReason,
        request_id: Option<String>,
    ) -> Self {
        Self::Error {
            message,
            reason: Some(reason),
            request_id,
        }
    }

    pub fn error_with_request_id(
        message: String,
        reason: Option<WsErrorControlReason>,
        request_id: String,
    ) -> Self {
        Self::Error {
            message,
            reason,
            request_id: Some(request_id),
        }
    }

    pub fn pong_with_request_id(request_id: String, server_timestamp_ms: i64) -> Self {
        Self::Pong {
            request_id: Some(request_id),
            server_timestamp_ms,
        }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
