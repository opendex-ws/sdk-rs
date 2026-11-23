//! Error taxonomy for the realtime runtime.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ErrorCategory {
    Transport,
    Protocol,
    Lifecycle,
    Subscription,
    Auth,
    Resync,
    State,
    Unsupported,
}

impl ErrorCategory {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Transport => "transport",
            Self::Protocol => "protocol",
            Self::Lifecycle => "lifecycle",
            Self::Subscription => "subscription",
            Self::Auth => "auth",
            Self::Resync => "resync",
            Self::State => "state",
            Self::Unsupported => "unsupported",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    TransportConnectFailed,
    TransportClosed,
    TransportSendFailed,
    ProtocolMalformedFrame,
    ProtocolUnknownControl,
    ProtocolUnknownTopic,
    ProtocolUnmatchedRequestId,
    ProtocolWindowMismatch,
    CommandTimeout,
    CommandRejected,
    SessionClosed,
    AuthRequired,
    ParamsInvalid,
    TopicInvalid,
    CursorExpired,
    CursorKeyMismatch,
    CursorInvalid,
    SeedTimeout,
    Backpressure,
    AuthFailed,
    AuthChanged,
    ResyncFailed,
    SnapshotFailed,
    ReducerFailed,
    StateInvalid,
    UnsupportedValue,
    UnsupportedTopic,
    SubscriptionError,
}

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TransportConnectFailed => "TRANSPORT_CONNECT_FAILED",
            Self::TransportClosed => "TRANSPORT_CLOSED",
            Self::TransportSendFailed => "TRANSPORT_SEND_FAILED",
            Self::ProtocolMalformedFrame => "PROTOCOL_MALFORMED_FRAME",
            Self::ProtocolUnknownControl => "PROTOCOL_UNKNOWN_CONTROL",
            Self::ProtocolUnknownTopic => "PROTOCOL_UNKNOWN_TOPIC",
            Self::ProtocolUnmatchedRequestId => "PROTOCOL_UNMATCHED_REQUEST_ID",
            Self::ProtocolWindowMismatch => "PROTOCOL_WINDOW_MISMATCH",
            Self::CommandTimeout => "COMMAND_TIMEOUT",
            Self::CommandRejected => "COMMAND_REJECTED",
            Self::SessionClosed => "SESSION_CLOSED",
            Self::AuthRequired => "AUTH_REQUIRED",
            Self::ParamsInvalid => "PARAMS_INVALID",
            Self::TopicInvalid => "TOPIC_INVALID",
            Self::CursorExpired => "CURSOR_EXPIRED",
            Self::CursorKeyMismatch => "CURSOR_KEY_MISMATCH",
            Self::CursorInvalid => "CURSOR_INVALID",
            Self::SeedTimeout => "SEED_TIMEOUT",
            Self::Backpressure => "BACKPRESSURE",
            Self::AuthFailed => "AUTH_FAILED",
            Self::AuthChanged => "AUTH_CHANGED",
            Self::ResyncFailed => "RESYNC_FAILED",
            Self::SnapshotFailed => "SNAPSHOT_FAILED",
            Self::ReducerFailed => "REDUCER_FAILED",
            Self::StateInvalid => "STATE_INVALID",
            Self::UnsupportedValue => "UNSUPPORTED_VALUE",
            Self::UnsupportedTopic => "UNSUPPORTED_TOPIC",
            Self::SubscriptionError => "SUBSCRIPTION_ERROR",
        }
    }
}

/// Map a server `reason` string onto a stable error code.
pub fn map_reason(reason: Option<&str>) -> ErrorCode {
    match reason {
        Some("CURSOR_EXPIRED") => ErrorCode::CursorExpired,
        Some("CURSOR_KEY_MISMATCH") => ErrorCode::CursorKeyMismatch,
        Some("CURSOR_INVALID") => ErrorCode::CursorInvalid,
        Some("PARAMS_INVALID") => ErrorCode::ParamsInvalid,
        Some("TOPIC_INVALID") => ErrorCode::TopicInvalid,
        Some("SEED_TIMEOUT") => ErrorCode::SeedTimeout,
        Some("UNAUTHORIZED") => ErrorCode::AuthFailed,
        Some("backpressure") => ErrorCode::Backpressure,
        Some(_) => ErrorCode::CommandRejected,
        None => ErrorCode::ProtocolUnknownControl,
    }
}

pub fn is_cursor_reason(reason: Option<&str>) -> bool {
    matches!(
        reason,
        Some("CURSOR_EXPIRED")
            | Some("CURSOR_KEY_MISMATCH")
            | Some("CURSOR_INVALID")
            | Some("PARAMS_INVALID")
            | Some("SEED_TIMEOUT")
    )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealtimeError {
    pub category: ErrorCategory,
    pub code: ErrorCode,
    pub message: String,
    pub retryable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl RealtimeError {
    pub fn new(category: ErrorCategory, code: ErrorCode) -> Self {
        Self {
            category,
            code,
            message: code.as_str().to_string(),
            retryable: false,
            request_id: None,
            sub_id: None,
            topic: None,
            params: None,
            reason: None,
        }
    }

    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = message.into();
        self
    }

    pub fn retryable(mut self, retryable: bool) -> Self {
        self.retryable = retryable;
        self
    }

    pub fn with_request_id(mut self, request_id: impl Into<String>) -> Self {
        self.request_id = Some(request_id.into());
        self
    }

    pub fn with_sub_id(mut self, sub_id: impl Into<String>) -> Self {
        self.sub_id = Some(sub_id.into());
        self
    }

    pub fn with_topic(mut self, topic: impl Into<String>) -> Self {
        self.topic = Some(topic.into());
        self
    }

    pub fn with_params(mut self, params: Value) -> Self {
        self.params = Some(params);
        self
    }

    pub fn with_reason(mut self, reason: Option<String>) -> Self {
        self.reason = reason;
        self
    }

    pub fn code_str(&self) -> &'static str {
        self.code.as_str()
    }

    /// JSON representation used by protocol events and diagnostics.
    pub fn to_value(&self) -> Value {
        let mut value = serde_json::to_value(self).expect("error serializes");
        if let Value::Object(map) = &mut value {
            map.insert(
                "category".into(),
                Value::String(self.category.as_str().into()),
            );
            map.insert("code".into(), Value::String(self.code.as_str().into()));
        }
        value
    }

    pub fn timeout(request_id: &str, topic: Option<&str>, sub_id: Option<&str>) -> Self {
        let mut error = Self::new(ErrorCategory::Lifecycle, ErrorCode::CommandTimeout)
            .with_message("lifecycle command timed out")
            .retryable(true)
            .with_request_id(request_id);
        if let Some(topic) = topic {
            error = error.with_topic(topic);
        }
        if let Some(sub_id) = sub_id {
            error = error.with_sub_id(sub_id);
        }
        error
    }
}

impl fmt::Display for RealtimeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.code_str(), self.message)
    }
}

impl std::error::Error for RealtimeError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_known_and_unknown_reasons() {
        assert_eq!(map_reason(Some("CURSOR_EXPIRED")), ErrorCode::CursorExpired);
        assert_eq!(map_reason(Some("UNAUTHORIZED")), ErrorCode::AuthFailed);
        assert_eq!(map_reason(Some("backpressure")), ErrorCode::Backpressure);
        assert_eq!(map_reason(Some("WAT")), ErrorCode::CommandRejected);
        assert!(is_cursor_reason(Some("SEED_TIMEOUT")));
        assert!(!is_cursor_reason(Some("UNAUTHORIZED")));
    }
}
