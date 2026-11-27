pub use crate::prelude::*;

/// Query parameters for polymarket_deploy_status
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PolymarketDeployStatusQueryRequest {
    /// Must be the user's deposit wallet if sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Relayer transaction to check
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
}

impl PolymarketDeployStatusQueryRequest {
    pub fn builder() -> PolymarketDeployStatusQueryRequestBuilder {
        <PolymarketDeployStatusQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketDeployStatusQueryRequestBuilder {
    address: Option<String>,
    transaction_id: Option<String>,
}

impl PolymarketDeployStatusQueryRequestBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn transaction_id(mut self, value: impl Into<String>) -> Self {
        self.transaction_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PolymarketDeployStatusQueryRequest`].
    pub fn build(self) -> Result<PolymarketDeployStatusQueryRequest, BuildError> {
        Ok(PolymarketDeployStatusQueryRequest {
            address: self.address,
            transaction_id: self.transaction_id,
        })
    }
}

