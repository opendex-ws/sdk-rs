pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PolymarketDeployRequest {
    /// Must be the user's deposit wallet if sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Wait for the deployment result. Default `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wait: Option<bool>,
}

impl PolymarketDeployRequest {
    pub fn builder() -> PolymarketDeployRequestBuilder {
        <PolymarketDeployRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketDeployRequestBuilder {
    address: Option<String>,
    wait: Option<bool>,
}

impl PolymarketDeployRequestBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn wait(mut self, value: bool) -> Self {
        self.wait = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PolymarketDeployRequest`].
    pub fn build(self) -> Result<PolymarketDeployRequest, BuildError> {
        Ok(PolymarketDeployRequest {
            address: self.address,
            wait: self.wait,
        })
    }
}

