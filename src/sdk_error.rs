//! Shared error envelope for REST, realtime, and local validation failures.

use crate::error::ApiError;
use crate::realtime::errors::RealtimeError;
use serde_json::json;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorLayer {
    Rest,
    Realtime,
    Validation,
    Transport,
}

impl ErrorLayer {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Rest => "rest",
            Self::Realtime => "realtime",
            Self::Validation => "validation",
            Self::Transport => "transport",
        }
    }
}

/// One shape for retry, logging, and display across every SDK layer.
#[derive(Debug)]
pub struct SdkError {
    pub layer: ErrorLayer,
    pub code: String,
    pub message: String,
    pub status_code: Option<u16>,
    pub retryable: bool,
    pub details: Option<serde_json::Value>,
    source: Option<Box<dyn std::error::Error + 'static>>,
}

impl SdkError {
    pub fn new(layer: ErrorLayer, code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            layer,
            code: code.into(),
            message: message.into(),
            status_code: None,
            retryable: false,
            details: None,
            source: None,
        }
    }

    pub fn validation(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(ErrorLayer::Validation, code, message)
    }

    pub fn transport(code: impl Into<String>, message: impl Into<String>) -> Self {
        let mut error = Self::new(ErrorLayer::Transport, code, message);
        error.retryable = true;
        error
    }

    pub fn rest(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(ErrorLayer::Rest, code, message)
    }

    pub fn with_status(mut self, status_code: u16) -> Self {
        self.status_code = Some(status_code);
        self.retryable = status_code == 408 || status_code == 429 || status_code >= 500;
        self
    }

    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = Some(details);
        self
    }

    pub fn with_source(mut self, source: impl std::error::Error + 'static) -> Self {
        self.source = Some(Box::new(source));
        self
    }
}

impl fmt::Display for SdkError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.message.is_empty() || self.message == self.code {
            write!(formatter, "{}", self.code)
        } else {
            write!(formatter, "{}: {}", self.code, self.message)
        }
    }
}

impl std::error::Error for SdkError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source.as_deref()
    }
}

impl From<RealtimeError> for SdkError {
    fn from(error: RealtimeError) -> Self {
        let code = error.code_str().to_string();
        let message = error.message.clone();
        let details = json!({
            "category": error.category.as_str(),
            "requestId": error.request_id,
            "subId": error.sub_id,
            "topic": error.topic,
            "reason": error.reason,
        });
        let retryable = error.retryable;
        let mut envelope = SdkError::new(ErrorLayer::Realtime, code, message)
            .with_details(details)
            .with_source(error);
        envelope.retryable = retryable;
        envelope
    }
}

impl From<ApiError> for SdkError {
    fn from(error: ApiError) -> Self {
        let status = api_status(&error);
        let layer = if matches!(error, ApiError::Network(_)) {
            ErrorLayer::Transport
        } else {
            ErrorLayer::Rest
        };
        let code = api_code(&error);
        let mut envelope = SdkError::new(layer, code, error.to_string()).with_source(error);
        if let Some(status) = status {
            envelope = envelope.with_status(status);
        }
        if layer == ErrorLayer::Transport {
            envelope.retryable = true;
        }
        envelope
    }
}

fn api_status(error: &ApiError) -> Option<u16> {
    match error {
        ApiError::BadRequestError { .. } => Some(400),
        ApiError::UnauthorizedError { .. } => Some(401),
        ApiError::ForbiddenError { .. } => Some(403),
        ApiError::NotFoundError { .. } => Some(404),
        ApiError::ConflictError { .. } => Some(409),
        ApiError::PreconditionFailedError { .. } => Some(412),
        ApiError::ContentTooLargeError { .. } => Some(413),
        ApiError::UnsupportedMediaTypeError { .. } => Some(415),
        ApiError::UnprocessableEntityError { .. } => Some(422),
        ApiError::TooManyRequestsError { .. } => Some(429),
        ApiError::InternalServerError { .. } => Some(500),
        ApiError::NotImplementedError { .. } => Some(501),
        ApiError::BadGatewayError { .. } => Some(502),
        ApiError::ServiceUnavailableError { .. } => Some(503),
        ApiError::GatewayTimeoutError { .. } => Some(504),
        ApiError::Http { status, .. } => Some(*status),
        _ => None,
    }
}

fn api_code(error: &ApiError) -> String {
    if let Some(status) = api_status(error) {
        return format!("HTTP_{status}");
    }
    match error {
        ApiError::Network(_) => "NETWORK_ERROR".into(),
        ApiError::Serialization(_) => "SERIALIZATION_ERROR".into(),
        ApiError::Configuration(_) => "CONFIGURATION_ERROR".into(),
        ApiError::InvalidHeader => "INVALID_HEADER".into(),
        ApiError::RequestClone => "REQUEST_CLONE_FAILED".into(),
        ApiError::StreamTerminated => "STREAM_TERMINATED".into(),
        ApiError::StreamTimeout => "STREAM_TIMEOUT".into(),
        ApiError::SseParseError(_) => "SSE_PARSE_ERROR".into(),
        _ => "REST_REQUEST_FAILED".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::realtime::errors::{ErrorCategory, ErrorCode};

    #[test]
    fn api_errors_map_to_rest_envelope() {
        let error = ApiError::Http {
            status: 429,
            message: "slow down".into(),
        };
        let envelope = SdkError::from(error);
        assert_eq!(envelope.layer, ErrorLayer::Rest);
        assert_eq!(envelope.code, "HTTP_429");
        assert_eq!(envelope.status_code, Some(429));
        assert!(envelope.retryable);
    }

    #[test]
    fn realtime_errors_map_to_realtime_envelope() {
        let error = RealtimeError::new(ErrorCategory::State, ErrorCode::StateInvalid)
            .with_message("bad row")
            .retryable(true);
        let envelope = SdkError::from(error);
        assert_eq!(envelope.layer, ErrorLayer::Realtime);
        assert_eq!(envelope.code, "STATE_INVALID");
        assert!(envelope.retryable);
    }

    #[test]
    fn validation_errors_are_not_retryable() {
        let error = SdkError::validation("INVALID_AMOUNT", "invalid withdrawal amount");
        assert_eq!(error.layer, ErrorLayer::Validation);
        assert!(!error.retryable);
    }
}
