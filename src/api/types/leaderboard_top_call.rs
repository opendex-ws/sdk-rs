pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LeaderboardTopCall {
    #[serde(rename = "callTimestamp")]
    #[serde(default)]
    pub call_timestamp: i64,
    pub chain: SupportedChainName,
    #[serde(rename = "returnPercent")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub return_percent: f64,
    #[serde(rename = "tokenAddress")]
    #[serde(default)]
    pub token_address: Address,
    #[serde(rename = "tokenSymbol")]
    #[serde(default)]
    pub token_symbol: String,
}

impl LeaderboardTopCall {
    pub fn builder() -> LeaderboardTopCallBuilder {
        <LeaderboardTopCallBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LeaderboardTopCallBuilder {
    call_timestamp: Option<i64>,
    chain: Option<SupportedChainName>,
    return_percent: Option<f64>,
    token_address: Option<Address>,
    token_symbol: Option<String>,
}

impl LeaderboardTopCallBuilder {
    pub fn call_timestamp(mut self, value: i64) -> Self {
        self.call_timestamp = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn return_percent(mut self, value: f64) -> Self {
        self.return_percent = Some(value);
        self
    }

    pub fn token_address(mut self, value: Address) -> Self {
        self.token_address = Some(value);
        self
    }

    pub fn token_symbol(mut self, value: impl Into<String>) -> Self {
        self.token_symbol = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`LeaderboardTopCall`].
    /// This method will fail if any of the following fields are not set:
    /// - [`call_timestamp`](LeaderboardTopCallBuilder::call_timestamp)
    /// - [`chain`](LeaderboardTopCallBuilder::chain)
    /// - [`return_percent`](LeaderboardTopCallBuilder::return_percent)
    /// - [`token_address`](LeaderboardTopCallBuilder::token_address)
    /// - [`token_symbol`](LeaderboardTopCallBuilder::token_symbol)
    pub fn build(self) -> Result<LeaderboardTopCall, BuildError> {
        Ok(LeaderboardTopCall {
            call_timestamp: self
                .call_timestamp
                .ok_or_else(|| BuildError::missing_field("call_timestamp"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            return_percent: self
                .return_percent
                .ok_or_else(|| BuildError::missing_field("return_percent"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            token_symbol: self
                .token_symbol
                .ok_or_else(|| BuildError::missing_field("token_symbol"))?,
        })
    }
}
