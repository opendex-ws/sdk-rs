pub use crate::prelude::*;

/// Cancel result.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PolymarketCancelResponse {
    /// Always `cancelled`.
    pub status: String,
    /// Always `true`.
    pub upstream_cancel: bool,
    /// CLOB reply as sent: `canceled` and `not_canceled`.
    pub upstream_cancel_body: HashMap<String, serde_json::Value>,
}

impl PolymarketCancelResponse {
    pub fn builder() -> PolymarketCancelResponseBuilder {
        <PolymarketCancelResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketCancelResponseBuilder {
    status: Option<String>,
    upstream_cancel: Option<bool>,
    upstream_cancel_body: Option<HashMap<String, serde_json::Value>>,
}

impl PolymarketCancelResponseBuilder {
    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn upstream_cancel(mut self, value: bool) -> Self {
        self.upstream_cancel = Some(value);
        self
    }

    pub fn upstream_cancel_body(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.upstream_cancel_body = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PolymarketCancelResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](PolymarketCancelResponseBuilder::status)
    /// - [`upstream_cancel`](PolymarketCancelResponseBuilder::upstream_cancel)
    /// - [`upstream_cancel_body`](PolymarketCancelResponseBuilder::upstream_cancel_body)
    pub fn build(self) -> Result<PolymarketCancelResponse, BuildError> {
        Ok(PolymarketCancelResponse {
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            upstream_cancel: self
                .upstream_cancel
                .ok_or_else(|| BuildError::missing_field("upstream_cancel"))?,
            upstream_cancel_body: self
                .upstream_cancel_body
                .ok_or_else(|| BuildError::missing_field("upstream_cancel_body"))?,
        })
    }
}
