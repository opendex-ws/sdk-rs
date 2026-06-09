pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsHolderCount {
    pub chain: SupportedChainName,
    #[serde(rename = "nonZeroHolders")]
    #[serde(default)]
    pub non_zero_holders: i64,
    #[serde(rename = "tokenAddress")]
    #[serde(default)]
    pub token_address: String,
    #[serde(rename = "uniqueHolders")]
    #[serde(default)]
    pub unique_holders: i64,
}

impl WsHolderCount {
    pub fn builder() -> WsHolderCountBuilder {
        <WsHolderCountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsHolderCountBuilder {
    chain: Option<SupportedChainName>,
    non_zero_holders: Option<i64>,
    token_address: Option<String>,
    unique_holders: Option<i64>,
}

impl WsHolderCountBuilder {
    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn non_zero_holders(mut self, value: i64) -> Self {
        self.non_zero_holders = Some(value);
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    pub fn unique_holders(mut self, value: i64) -> Self {
        self.unique_holders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsHolderCount`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](WsHolderCountBuilder::chain)
    /// - [`non_zero_holders`](WsHolderCountBuilder::non_zero_holders)
    /// - [`token_address`](WsHolderCountBuilder::token_address)
    /// - [`unique_holders`](WsHolderCountBuilder::unique_holders)
    pub fn build(self) -> Result<WsHolderCount, BuildError> {
        Ok(WsHolderCount {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            non_zero_holders: self
                .non_zero_holders
                .ok_or_else(|| BuildError::missing_field("non_zero_holders"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            unique_holders: self
                .unique_holders
                .ok_or_else(|| BuildError::missing_field("unique_holders"))?,
        })
    }
}
