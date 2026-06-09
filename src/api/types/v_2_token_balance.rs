pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct V2TokenBalance {
    #[serde(default)]
    pub balance: StringEncodedDecimal,
    #[serde(rename = "blockNumber")]
    #[serde(default)]
    pub block_number: i64,
    #[serde(rename = "priceUsd")]
    #[serde(default)]
    pub price_usd: StringEncodedDecimal,
    #[serde(rename = "tokenAddress")]
    #[serde(default)]
    pub token_address: String,
    #[serde(rename = "tokenDecimals")]
    #[serde(default)]
    pub token_decimals: i64,
    #[serde(rename = "tokenName")]
    #[serde(default)]
    pub token_name: String,
    #[serde(rename = "tokenSymbol")]
    #[serde(default)]
    pub token_symbol: String,
    #[serde(rename = "valueUsd")]
    #[serde(default)]
    pub value_usd: StringEncodedDecimal,
}

impl V2TokenBalance {
    pub fn builder() -> V2TokenBalanceBuilder {
        <V2TokenBalanceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct V2TokenBalanceBuilder {
    balance: Option<StringEncodedDecimal>,
    block_number: Option<i64>,
    price_usd: Option<StringEncodedDecimal>,
    token_address: Option<String>,
    token_decimals: Option<i64>,
    token_name: Option<String>,
    token_symbol: Option<String>,
    value_usd: Option<StringEncodedDecimal>,
}

impl V2TokenBalanceBuilder {
    pub fn balance(mut self, value: StringEncodedDecimal) -> Self {
        self.balance = Some(value);
        self
    }

    pub fn block_number(mut self, value: i64) -> Self {
        self.block_number = Some(value);
        self
    }

    pub fn price_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.price_usd = Some(value);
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

    pub fn token_name(mut self, value: impl Into<String>) -> Self {
        self.token_name = Some(value.into());
        self
    }

    pub fn token_symbol(mut self, value: impl Into<String>) -> Self {
        self.token_symbol = Some(value.into());
        self
    }

    pub fn value_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.value_usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`V2TokenBalance`].
    /// This method will fail if any of the following fields are not set:
    /// - [`balance`](V2TokenBalanceBuilder::balance)
    /// - [`block_number`](V2TokenBalanceBuilder::block_number)
    /// - [`price_usd`](V2TokenBalanceBuilder::price_usd)
    /// - [`token_address`](V2TokenBalanceBuilder::token_address)
    /// - [`token_decimals`](V2TokenBalanceBuilder::token_decimals)
    /// - [`token_name`](V2TokenBalanceBuilder::token_name)
    /// - [`token_symbol`](V2TokenBalanceBuilder::token_symbol)
    /// - [`value_usd`](V2TokenBalanceBuilder::value_usd)
    pub fn build(self) -> Result<V2TokenBalance, BuildError> {
        Ok(V2TokenBalance {
            balance: self
                .balance
                .ok_or_else(|| BuildError::missing_field("balance"))?,
            block_number: self
                .block_number
                .ok_or_else(|| BuildError::missing_field("block_number"))?,
            price_usd: self
                .price_usd
                .ok_or_else(|| BuildError::missing_field("price_usd"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            token_decimals: self
                .token_decimals
                .ok_or_else(|| BuildError::missing_field("token_decimals"))?,
            token_name: self
                .token_name
                .ok_or_else(|| BuildError::missing_field("token_name"))?,
            token_symbol: self
                .token_symbol
                .ok_or_else(|| BuildError::missing_field("token_symbol"))?,
            value_usd: self
                .value_usd
                .ok_or_else(|| BuildError::missing_field("value_usd"))?,
        })
    }
}
