pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DevTokensResponse {
    #[serde(rename = "devAddress")]
    #[serde(default)]
    pub dev_address: String,
    #[serde(default)]
    pub stats: DevTokensStats,
    #[serde(default)]
    pub tokens: Vec<DevTokenItem>,
}

impl DevTokensResponse {
    pub fn builder() -> DevTokensResponseBuilder {
        <DevTokensResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DevTokensResponseBuilder {
    dev_address: Option<String>,
    stats: Option<DevTokensStats>,
    tokens: Option<Vec<DevTokenItem>>,
}

impl DevTokensResponseBuilder {
    pub fn dev_address(mut self, value: impl Into<String>) -> Self {
        self.dev_address = Some(value.into());
        self
    }

    pub fn stats(mut self, value: DevTokensStats) -> Self {
        self.stats = Some(value);
        self
    }

    pub fn tokens(mut self, value: Vec<DevTokenItem>) -> Self {
        self.tokens = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DevTokensResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`dev_address`](DevTokensResponseBuilder::dev_address)
    /// - [`stats`](DevTokensResponseBuilder::stats)
    /// - [`tokens`](DevTokensResponseBuilder::tokens)
    pub fn build(self) -> Result<DevTokensResponse, BuildError> {
        Ok(DevTokensResponse {
            dev_address: self
                .dev_address
                .ok_or_else(|| BuildError::missing_field("dev_address"))?,
            stats: self
                .stats
                .ok_or_else(|| BuildError::missing_field("stats"))?,
            tokens: self
                .tokens
                .ok_or_else(|| BuildError::missing_field("tokens"))?,
        })
    }
}
