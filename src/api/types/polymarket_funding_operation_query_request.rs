pub use crate::prelude::*;

/// Query parameters for polymarket_funding_operation
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PolymarketFundingOperationQueryRequest {
    /// Operation ID
    #[serde(rename = "operationId")]
    pub operation_id: String,
}

impl PolymarketFundingOperationQueryRequest {
    pub fn builder() -> PolymarketFundingOperationQueryRequestBuilder {
        <PolymarketFundingOperationQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketFundingOperationQueryRequestBuilder {
    operation_id: Option<String>,
}

impl PolymarketFundingOperationQueryRequestBuilder {
    pub fn operation_id(mut self, value: impl Into<String>) -> Self {
        self.operation_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PolymarketFundingOperationQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`operation_id`](PolymarketFundingOperationQueryRequestBuilder::operation_id)
    pub fn build(self) -> Result<PolymarketFundingOperationQueryRequest, BuildError> {
        Ok(PolymarketFundingOperationQueryRequest {
            operation_id: self
                .operation_id
                .ok_or_else(|| BuildError::missing_field("operation_id"))?,
        })
    }
}
