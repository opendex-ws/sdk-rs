pub use crate::prelude::*;

/// Standard response body for API errors, containing a machine-readable error category and a human-readable explanation.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ErrorResponse {
    /// Optional specific error code, such as `venue_wallets_preparing`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Machine-readable error category matching the HTTP status, such as `NOT_FOUND`.
    pub error: String,
    /// Human-readable explanation of the error. Match on `error` instead.
    pub message: String,
    /// When `true`, retry after the response's Retry-After delay.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retryable: Option<bool>,
}

impl ErrorResponse {
    pub fn builder() -> ErrorResponseBuilder {
        <ErrorResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ErrorResponseBuilder {
    code: Option<String>,
    error: Option<String>,
    message: Option<String>,
    retryable: Option<bool>,
}

impl ErrorResponseBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn retryable(mut self, value: bool) -> Self {
        self.retryable = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ErrorResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`error`](ErrorResponseBuilder::error)
    /// - [`message`](ErrorResponseBuilder::message)
    pub fn build(self) -> Result<ErrorResponse, BuildError> {
        Ok(ErrorResponse {
            code: self.code,
            error: self
                .error
                .ok_or_else(|| BuildError::missing_field("error"))?,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
            retryable: self.retryable,
        })
    }
}
