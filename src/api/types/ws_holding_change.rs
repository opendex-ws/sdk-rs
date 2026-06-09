pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsHoldingChange {
    pub chain: SupportedChainName,
    #[serde(rename = "classificationType")]
    #[serde(default)]
    pub classification_type: String,
    #[serde(rename = "nonZeroCount")]
    #[serde(default)]
    pub non_zero_count: i64,
    #[serde(rename = "tokenAddress")]
    #[serde(default)]
    pub token_address: String,
    #[serde(rename = "tokenBalance")]
    #[serde(default)]
    pub token_balance: String,
    #[serde(rename = "tokenDecimals")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_decimals: Option<i64>,
}

impl WsHoldingChange {
    pub fn builder() -> WsHoldingChangeBuilder {
        <WsHoldingChangeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsHoldingChangeBuilder {
    chain: Option<SupportedChainName>,
    classification_type: Option<String>,
    non_zero_count: Option<i64>,
    token_address: Option<String>,
    token_balance: Option<String>,
    token_decimals: Option<i64>,
}

impl WsHoldingChangeBuilder {
    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn classification_type(mut self, value: impl Into<String>) -> Self {
        self.classification_type = Some(value.into());
        self
    }

    pub fn non_zero_count(mut self, value: i64) -> Self {
        self.non_zero_count = Some(value);
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    pub fn token_balance(mut self, value: impl Into<String>) -> Self {
        self.token_balance = Some(value.into());
        self
    }

    pub fn token_decimals(mut self, value: i64) -> Self {
        self.token_decimals = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsHoldingChange`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](WsHoldingChangeBuilder::chain)
    /// - [`classification_type`](WsHoldingChangeBuilder::classification_type)
    /// - [`non_zero_count`](WsHoldingChangeBuilder::non_zero_count)
    /// - [`token_address`](WsHoldingChangeBuilder::token_address)
    /// - [`token_balance`](WsHoldingChangeBuilder::token_balance)
    pub fn build(self) -> Result<WsHoldingChange, BuildError> {
        Ok(WsHoldingChange {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            classification_type: self
                .classification_type
                .ok_or_else(|| BuildError::missing_field("classification_type"))?,
            non_zero_count: self
                .non_zero_count
                .ok_or_else(|| BuildError::missing_field("non_zero_count"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            token_balance: self
                .token_balance
                .ok_or_else(|| BuildError::missing_field("token_balance"))?,
            token_decimals: self.token_decimals,
        })
    }
}
