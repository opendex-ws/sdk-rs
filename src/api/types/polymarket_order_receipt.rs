pub use crate::prelude::*;

/// Order submission receipt.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PolymarketOrderReceipt {
    pub attribution_id: String,
    pub state: PolymarketOrderState,
    /// CLOB reply as sent: `success`, `orderID`, `status`, `errorMsg`, `tradeIDs`. A recovered
    /// order also has `recovered: true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upstream_body: Option<HashMap<String, serde_json::Value>>,
    /// HTTP status of the CLOB reply.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upstream_status: Option<i64>,
}

impl PolymarketOrderReceipt {
    pub fn builder() -> PolymarketOrderReceiptBuilder {
        <PolymarketOrderReceiptBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketOrderReceiptBuilder {
    attribution_id: Option<String>,
    state: Option<PolymarketOrderState>,
    upstream_body: Option<HashMap<String, serde_json::Value>>,
    upstream_status: Option<i64>,
}

impl PolymarketOrderReceiptBuilder {
    pub fn attribution_id(mut self, value: impl Into<String>) -> Self {
        self.attribution_id = Some(value.into());
        self
    }

    pub fn state(mut self, value: PolymarketOrderState) -> Self {
        self.state = Some(value);
        self
    }

    pub fn upstream_body(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.upstream_body = Some(value);
        self
    }

    pub fn upstream_status(mut self, value: i64) -> Self {
        self.upstream_status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PolymarketOrderReceipt`].
    /// This method will fail if any of the following fields are not set:
    /// - [`attribution_id`](PolymarketOrderReceiptBuilder::attribution_id)
    /// - [`state`](PolymarketOrderReceiptBuilder::state)
    pub fn build(self) -> Result<PolymarketOrderReceipt, BuildError> {
        Ok(PolymarketOrderReceipt {
            attribution_id: self
                .attribution_id
                .ok_or_else(|| BuildError::missing_field("attribution_id"))?,
            state: self
                .state
                .ok_or_else(|| BuildError::missing_field("state"))?,
            upstream_body: self.upstream_body,
            upstream_status: self.upstream_status,
        })
    }
}
