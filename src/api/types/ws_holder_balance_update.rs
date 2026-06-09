pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsHolderBalanceUpdate {
    pub chain: SupportedChainName,
    #[serde(default)]
    pub holders: Vec<WsHolderBalance>,
    #[serde(rename = "tokenAddress")]
    #[serde(default)]
    pub token_address: String,
    #[serde(rename = "tokenDecimals")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_decimals: Option<i64>,
}

impl WsHolderBalanceUpdate {
    pub fn builder() -> WsHolderBalanceUpdateBuilder {
        <WsHolderBalanceUpdateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsHolderBalanceUpdateBuilder {
    chain: Option<SupportedChainName>,
    holders: Option<Vec<WsHolderBalance>>,
    token_address: Option<String>,
    token_decimals: Option<i64>,
}

impl WsHolderBalanceUpdateBuilder {
    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn holders(mut self, value: Vec<WsHolderBalance>) -> Self {
        self.holders = Some(value);
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    pub fn token_decimals(mut self, value: i64) -> Self {
        self.token_decimals = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsHolderBalanceUpdate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](WsHolderBalanceUpdateBuilder::chain)
    /// - [`holders`](WsHolderBalanceUpdateBuilder::holders)
    /// - [`token_address`](WsHolderBalanceUpdateBuilder::token_address)
    pub fn build(self) -> Result<WsHolderBalanceUpdate, BuildError> {
        Ok(WsHolderBalanceUpdate {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            holders: self
                .holders
                .ok_or_else(|| BuildError::missing_field("holders"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            token_decimals: self.token_decimals,
        })
    }
}
