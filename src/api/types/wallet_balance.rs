pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WalletBalance {
    #[serde(default)]
    pub balance: StringEncodedDecimal,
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

impl WalletBalance {
    pub fn builder() -> WalletBalanceBuilder {
        <WalletBalanceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletBalanceBuilder {
    balance: Option<StringEncodedDecimal>,
    price_usd: Option<StringEncodedDecimal>,
    token_address: Option<String>,
    token_decimals: Option<i64>,
    token_name: Option<String>,
    token_symbol: Option<String>,
    value_usd: Option<StringEncodedDecimal>,
}

impl WalletBalanceBuilder {
    pub fn balance(mut self, value: StringEncodedDecimal) -> Self {
        self.balance = Some(value);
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

    /// Consumes the builder and constructs a [`WalletBalance`].
    /// This method will fail if any of the following fields are not set:
    /// - [`balance`](WalletBalanceBuilder::balance)
    /// - [`price_usd`](WalletBalanceBuilder::price_usd)
    /// - [`token_address`](WalletBalanceBuilder::token_address)
    /// - [`token_decimals`](WalletBalanceBuilder::token_decimals)
    /// - [`token_name`](WalletBalanceBuilder::token_name)
    /// - [`token_symbol`](WalletBalanceBuilder::token_symbol)
    /// - [`value_usd`](WalletBalanceBuilder::value_usd)
    pub fn build(self) -> Result<WalletBalance, BuildError> {
        Ok(WalletBalance {
            balance: self
                .balance
                .ok_or_else(|| BuildError::missing_field("balance"))?,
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
