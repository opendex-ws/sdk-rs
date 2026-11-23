pub use crate::prelude::*;

/// A wallet asset holding that identifies the asset and reports its balance, USD price, and total USD value. Numeric fields provide number display values, while corresponding `*Str` fields provide exact decimal representations.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WalletAsset {
    /// This asset is the chain's USD stablecoin, so it funds a `FIAT` buy.
    /// The mirror of `isNative`: a client can find the spendable USD balance
    /// without knowing the stablecoin's address. False on every chain that does
    /// not support USD funding.
    #[serde(rename = "isFiat")]
    pub is_fiat: bool,
    /// Whether the asset is the chain's native currency rather than a token.
    #[serde(rename = "isNative")]
    pub is_native: bool,
    /// Price of one unit of the asset, in USD.
    #[serde(rename = "priceUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub price_usd: f64,
    /// Exact decimal string for `priceUsd`.
    #[serde(rename = "priceUsdStr")]
    pub price_usd_str: String,
    /// Identity of the asset's token.
    pub token: TokenIdentity,
    /// Balance held, in whole tokens rather than raw base units.
    #[serde(rename = "tokensBalance")]
    #[serde(with = "crate::core::number_serializers")]
    pub tokens_balance: f64,
    /// Exact decimal string for `tokensBalance`.
    #[serde(rename = "tokensBalanceStr")]
    pub tokens_balance_str: String,
    /// Balance multiplied by price, in USD.
    #[serde(rename = "valueUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub value_usd: f64,
    /// Exact decimal string for `valueUsd`.
    #[serde(rename = "valueUsdStr")]
    pub value_usd_str: String,
}

impl WalletAsset {
    pub fn builder() -> WalletAssetBuilder {
        <WalletAssetBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletAssetBuilder {
    is_fiat: Option<bool>,
    is_native: Option<bool>,
    price_usd: Option<f64>,
    price_usd_str: Option<String>,
    token: Option<TokenIdentity>,
    tokens_balance: Option<f64>,
    tokens_balance_str: Option<String>,
    value_usd: Option<f64>,
    value_usd_str: Option<String>,
}

impl WalletAssetBuilder {
    pub fn is_fiat(mut self, value: bool) -> Self {
        self.is_fiat = Some(value);
        self
    }

    pub fn is_native(mut self, value: bool) -> Self {
        self.is_native = Some(value);
        self
    }

    pub fn price_usd(mut self, value: f64) -> Self {
        self.price_usd = Some(value);
        self
    }

    pub fn price_usd_str(mut self, value: impl Into<String>) -> Self {
        self.price_usd_str = Some(value.into());
        self
    }

    pub fn token(mut self, value: TokenIdentity) -> Self {
        self.token = Some(value);
        self
    }

    pub fn tokens_balance(mut self, value: f64) -> Self {
        self.tokens_balance = Some(value);
        self
    }

    pub fn tokens_balance_str(mut self, value: impl Into<String>) -> Self {
        self.tokens_balance_str = Some(value.into());
        self
    }

    pub fn value_usd(mut self, value: f64) -> Self {
        self.value_usd = Some(value);
        self
    }

    pub fn value_usd_str(mut self, value: impl Into<String>) -> Self {
        self.value_usd_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WalletAsset`].
    /// This method will fail if any of the following fields are not set:
    /// - [`is_fiat`](WalletAssetBuilder::is_fiat)
    /// - [`is_native`](WalletAssetBuilder::is_native)
    /// - [`price_usd`](WalletAssetBuilder::price_usd)
    /// - [`price_usd_str`](WalletAssetBuilder::price_usd_str)
    /// - [`token`](WalletAssetBuilder::token)
    /// - [`tokens_balance`](WalletAssetBuilder::tokens_balance)
    /// - [`tokens_balance_str`](WalletAssetBuilder::tokens_balance_str)
    /// - [`value_usd`](WalletAssetBuilder::value_usd)
    /// - [`value_usd_str`](WalletAssetBuilder::value_usd_str)
    pub fn build(self) -> Result<WalletAsset, BuildError> {
        Ok(WalletAsset {
            is_fiat: self
                .is_fiat
                .ok_or_else(|| BuildError::missing_field("is_fiat"))?,
            is_native: self
                .is_native
                .ok_or_else(|| BuildError::missing_field("is_native"))?,
            price_usd: self
                .price_usd
                .ok_or_else(|| BuildError::missing_field("price_usd"))?,
            price_usd_str: self
                .price_usd_str
                .ok_or_else(|| BuildError::missing_field("price_usd_str"))?,
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
            tokens_balance: self
                .tokens_balance
                .ok_or_else(|| BuildError::missing_field("tokens_balance"))?,
            tokens_balance_str: self
                .tokens_balance_str
                .ok_or_else(|| BuildError::missing_field("tokens_balance_str"))?,
            value_usd: self
                .value_usd
                .ok_or_else(|| BuildError::missing_field("value_usd"))?,
            value_usd_str: self
                .value_usd_str
                .ok_or_else(|| BuildError::missing_field("value_usd_str"))?,
        })
    }
}
