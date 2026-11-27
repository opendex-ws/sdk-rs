pub use crate::prelude::*;

/// Query parameters for wallets_flows
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WalletsFlowsQueryRequest {
    /// `24h` (default) or `15m`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    /// `SOL`, `RH`, or omitted for both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<String>,
}

impl WalletsFlowsQueryRequest {
    pub fn builder() -> WalletsFlowsQueryRequestBuilder {
        <WalletsFlowsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletsFlowsQueryRequestBuilder {
    window: Option<String>,
    chain: Option<String>,
}

impl WalletsFlowsQueryRequestBuilder {
    pub fn window(mut self, value: impl Into<String>) -> Self {
        self.window = Some(value.into());
        self
    }

    pub fn chain(mut self, value: impl Into<String>) -> Self {
        self.chain = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WalletsFlowsQueryRequest`].
    pub fn build(self) -> Result<WalletsFlowsQueryRequest, BuildError> {
        Ok(WalletsFlowsQueryRequest {
            window: self.window,
            chain: self.chain,
        })
    }
}

