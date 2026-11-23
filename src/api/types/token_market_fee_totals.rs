pub use crate::prelude::*;

/// Aggregate gas, MEV, platform, creator, cashback, total, and net fee amounts in USD and the chain’s native or quote-token currency.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenMarketFeeTotals {
    /// Cashback credited back to the trader.
    #[serde(rename = "cashbackNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub cashback_native: f64,
    /// Exact decimal string for `cashbackNative`.
    #[serde(rename = "cashbackNativeStr")]
    pub cashback_native_str: String,
    /// Cashback credited back to the trader, in USD.
    #[serde(rename = "cashbackUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub cashback_usd: f64,
    /// Exact decimal string for `cashbackUsd`.
    #[serde(rename = "cashbackUsdStr")]
    pub cashback_usd_str: String,
    /// Fee paid to the token creator.
    #[serde(rename = "creatorFeeNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub creator_fee_native: f64,
    /// Exact decimal string for `creatorFeeNative`.
    #[serde(rename = "creatorFeeNativeStr")]
    pub creator_fee_native_str: String,
    /// Fee paid to the token creator, in USD. Included in `totalFeeUsd` and `netFeeUsd`.
    #[serde(rename = "creatorFeeUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub creator_fee_usd: f64,
    /// Exact decimal string for `creatorFeeUsd`.
    #[serde(rename = "creatorFeeUsdStr")]
    pub creator_fee_usd_str: String,
    /// Network gas fee paid for the swap.
    #[serde(rename = "gasFeeNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub gas_fee_native: f64,
    /// Exact decimal string for `gasFeeNative`.
    #[serde(rename = "gasFeeNativeStr")]
    pub gas_fee_native_str: String,
    /// Network gas fee paid for the swap, in USD.
    #[serde(rename = "gasFeeUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub gas_fee_usd: f64,
    /// Exact decimal string for `gasFeeUsd`.
    #[serde(rename = "gasFeeUsdStr")]
    pub gas_fee_usd_str: String,
    /// Fee paid for MEV protection.
    #[serde(rename = "mevFeeNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub mev_fee_native: f64,
    /// Exact decimal string for `mevFeeNative`.
    #[serde(rename = "mevFeeNativeStr")]
    pub mev_fee_native_str: String,
    /// Fee paid for MEV protection, in USD.
    #[serde(rename = "mevFeeUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub mev_fee_usd: f64,
    /// Exact decimal string for `mevFeeUsd`.
    #[serde(rename = "mevFeeUsdStr")]
    pub mev_fee_usd_str: String,
    /// Same value as `totalFeeNative` in these totals.
    #[serde(rename = "netFeeNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub net_fee_native: f64,
    /// Exact decimal string for `netFeeNative`.
    #[serde(rename = "netFeeNativeStr")]
    pub net_fee_native_str: String,
    /// Same value as `totalFeeUsd` in these totals.
    #[serde(rename = "netFeeUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub net_fee_usd: f64,
    /// Exact decimal string for `netFeeUsd`.
    #[serde(rename = "netFeeUsdStr")]
    pub net_fee_usd_str: String,
    /// Fee charged by the platform.
    #[serde(rename = "platformFeeNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub platform_fee_native: f64,
    /// Exact decimal string for `platformFeeNative`.
    #[serde(rename = "platformFeeNativeStr")]
    pub platform_fee_native_str: String,
    /// Fee charged by the platform, in USD.
    #[serde(rename = "platformFeeUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub platform_fee_usd: f64,
    /// Exact decimal string for `platformFeeUsd`.
    #[serde(rename = "platformFeeUsdStr")]
    pub platform_fee_usd_str: String,
    /// Gas, MEV, platform, creator, and cashback amounts added together.
    #[serde(rename = "totalFeeNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub total_fee_native: f64,
    /// Exact decimal string for `totalFeeNative`.
    #[serde(rename = "totalFeeNativeStr")]
    pub total_fee_native_str: String,
    /// Gas, MEV, platform, creator, and cashback amounts added together, in USD.
    #[serde(rename = "totalFeeUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub total_fee_usd: f64,
    /// Exact decimal string for `totalFeeUsd`.
    #[serde(rename = "totalFeeUsdStr")]
    pub total_fee_usd_str: String,
}

impl TokenMarketFeeTotals {
    pub fn builder() -> TokenMarketFeeTotalsBuilder {
        <TokenMarketFeeTotalsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketFeeTotalsBuilder {
    cashback_native: Option<f64>,
    cashback_native_str: Option<String>,
    cashback_usd: Option<f64>,
    cashback_usd_str: Option<String>,
    creator_fee_native: Option<f64>,
    creator_fee_native_str: Option<String>,
    creator_fee_usd: Option<f64>,
    creator_fee_usd_str: Option<String>,
    gas_fee_native: Option<f64>,
    gas_fee_native_str: Option<String>,
    gas_fee_usd: Option<f64>,
    gas_fee_usd_str: Option<String>,
    mev_fee_native: Option<f64>,
    mev_fee_native_str: Option<String>,
    mev_fee_usd: Option<f64>,
    mev_fee_usd_str: Option<String>,
    net_fee_native: Option<f64>,
    net_fee_native_str: Option<String>,
    net_fee_usd: Option<f64>,
    net_fee_usd_str: Option<String>,
    platform_fee_native: Option<f64>,
    platform_fee_native_str: Option<String>,
    platform_fee_usd: Option<f64>,
    platform_fee_usd_str: Option<String>,
    total_fee_native: Option<f64>,
    total_fee_native_str: Option<String>,
    total_fee_usd: Option<f64>,
    total_fee_usd_str: Option<String>,
}

impl TokenMarketFeeTotalsBuilder {
    pub fn cashback_native(mut self, value: f64) -> Self {
        self.cashback_native = Some(value);
        self
    }

    pub fn cashback_native_str(mut self, value: impl Into<String>) -> Self {
        self.cashback_native_str = Some(value.into());
        self
    }

    pub fn cashback_usd(mut self, value: f64) -> Self {
        self.cashback_usd = Some(value);
        self
    }

    pub fn cashback_usd_str(mut self, value: impl Into<String>) -> Self {
        self.cashback_usd_str = Some(value.into());
        self
    }

    pub fn creator_fee_native(mut self, value: f64) -> Self {
        self.creator_fee_native = Some(value);
        self
    }

    pub fn creator_fee_native_str(mut self, value: impl Into<String>) -> Self {
        self.creator_fee_native_str = Some(value.into());
        self
    }

    pub fn creator_fee_usd(mut self, value: f64) -> Self {
        self.creator_fee_usd = Some(value);
        self
    }

    pub fn creator_fee_usd_str(mut self, value: impl Into<String>) -> Self {
        self.creator_fee_usd_str = Some(value.into());
        self
    }

    pub fn gas_fee_native(mut self, value: f64) -> Self {
        self.gas_fee_native = Some(value);
        self
    }

    pub fn gas_fee_native_str(mut self, value: impl Into<String>) -> Self {
        self.gas_fee_native_str = Some(value.into());
        self
    }

    pub fn gas_fee_usd(mut self, value: f64) -> Self {
        self.gas_fee_usd = Some(value);
        self
    }

    pub fn gas_fee_usd_str(mut self, value: impl Into<String>) -> Self {
        self.gas_fee_usd_str = Some(value.into());
        self
    }

    pub fn mev_fee_native(mut self, value: f64) -> Self {
        self.mev_fee_native = Some(value);
        self
    }

    pub fn mev_fee_native_str(mut self, value: impl Into<String>) -> Self {
        self.mev_fee_native_str = Some(value.into());
        self
    }

    pub fn mev_fee_usd(mut self, value: f64) -> Self {
        self.mev_fee_usd = Some(value);
        self
    }

    pub fn mev_fee_usd_str(mut self, value: impl Into<String>) -> Self {
        self.mev_fee_usd_str = Some(value.into());
        self
    }

    pub fn net_fee_native(mut self, value: f64) -> Self {
        self.net_fee_native = Some(value);
        self
    }

    pub fn net_fee_native_str(mut self, value: impl Into<String>) -> Self {
        self.net_fee_native_str = Some(value.into());
        self
    }

    pub fn net_fee_usd(mut self, value: f64) -> Self {
        self.net_fee_usd = Some(value);
        self
    }

    pub fn net_fee_usd_str(mut self, value: impl Into<String>) -> Self {
        self.net_fee_usd_str = Some(value.into());
        self
    }

    pub fn platform_fee_native(mut self, value: f64) -> Self {
        self.platform_fee_native = Some(value);
        self
    }

    pub fn platform_fee_native_str(mut self, value: impl Into<String>) -> Self {
        self.platform_fee_native_str = Some(value.into());
        self
    }

    pub fn platform_fee_usd(mut self, value: f64) -> Self {
        self.platform_fee_usd = Some(value);
        self
    }

    pub fn platform_fee_usd_str(mut self, value: impl Into<String>) -> Self {
        self.platform_fee_usd_str = Some(value.into());
        self
    }

    pub fn total_fee_native(mut self, value: f64) -> Self {
        self.total_fee_native = Some(value);
        self
    }

    pub fn total_fee_native_str(mut self, value: impl Into<String>) -> Self {
        self.total_fee_native_str = Some(value.into());
        self
    }

    pub fn total_fee_usd(mut self, value: f64) -> Self {
        self.total_fee_usd = Some(value);
        self
    }

    pub fn total_fee_usd_str(mut self, value: impl Into<String>) -> Self {
        self.total_fee_usd_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketFeeTotals`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cashback_native`](TokenMarketFeeTotalsBuilder::cashback_native)
    /// - [`cashback_native_str`](TokenMarketFeeTotalsBuilder::cashback_native_str)
    /// - [`cashback_usd`](TokenMarketFeeTotalsBuilder::cashback_usd)
    /// - [`cashback_usd_str`](TokenMarketFeeTotalsBuilder::cashback_usd_str)
    /// - [`creator_fee_native`](TokenMarketFeeTotalsBuilder::creator_fee_native)
    /// - [`creator_fee_native_str`](TokenMarketFeeTotalsBuilder::creator_fee_native_str)
    /// - [`creator_fee_usd`](TokenMarketFeeTotalsBuilder::creator_fee_usd)
    /// - [`creator_fee_usd_str`](TokenMarketFeeTotalsBuilder::creator_fee_usd_str)
    /// - [`gas_fee_native`](TokenMarketFeeTotalsBuilder::gas_fee_native)
    /// - [`gas_fee_native_str`](TokenMarketFeeTotalsBuilder::gas_fee_native_str)
    /// - [`gas_fee_usd`](TokenMarketFeeTotalsBuilder::gas_fee_usd)
    /// - [`gas_fee_usd_str`](TokenMarketFeeTotalsBuilder::gas_fee_usd_str)
    /// - [`mev_fee_native`](TokenMarketFeeTotalsBuilder::mev_fee_native)
    /// - [`mev_fee_native_str`](TokenMarketFeeTotalsBuilder::mev_fee_native_str)
    /// - [`mev_fee_usd`](TokenMarketFeeTotalsBuilder::mev_fee_usd)
    /// - [`mev_fee_usd_str`](TokenMarketFeeTotalsBuilder::mev_fee_usd_str)
    /// - [`net_fee_native`](TokenMarketFeeTotalsBuilder::net_fee_native)
    /// - [`net_fee_native_str`](TokenMarketFeeTotalsBuilder::net_fee_native_str)
    /// - [`net_fee_usd`](TokenMarketFeeTotalsBuilder::net_fee_usd)
    /// - [`net_fee_usd_str`](TokenMarketFeeTotalsBuilder::net_fee_usd_str)
    /// - [`platform_fee_native`](TokenMarketFeeTotalsBuilder::platform_fee_native)
    /// - [`platform_fee_native_str`](TokenMarketFeeTotalsBuilder::platform_fee_native_str)
    /// - [`platform_fee_usd`](TokenMarketFeeTotalsBuilder::platform_fee_usd)
    /// - [`platform_fee_usd_str`](TokenMarketFeeTotalsBuilder::platform_fee_usd_str)
    /// - [`total_fee_native`](TokenMarketFeeTotalsBuilder::total_fee_native)
    /// - [`total_fee_native_str`](TokenMarketFeeTotalsBuilder::total_fee_native_str)
    /// - [`total_fee_usd`](TokenMarketFeeTotalsBuilder::total_fee_usd)
    /// - [`total_fee_usd_str`](TokenMarketFeeTotalsBuilder::total_fee_usd_str)
    pub fn build(self) -> Result<TokenMarketFeeTotals, BuildError> {
        Ok(TokenMarketFeeTotals {
            cashback_native: self
                .cashback_native
                .ok_or_else(|| BuildError::missing_field("cashback_native"))?,
            cashback_native_str: self
                .cashback_native_str
                .ok_or_else(|| BuildError::missing_field("cashback_native_str"))?,
            cashback_usd: self
                .cashback_usd
                .ok_or_else(|| BuildError::missing_field("cashback_usd"))?,
            cashback_usd_str: self
                .cashback_usd_str
                .ok_or_else(|| BuildError::missing_field("cashback_usd_str"))?,
            creator_fee_native: self
                .creator_fee_native
                .ok_or_else(|| BuildError::missing_field("creator_fee_native"))?,
            creator_fee_native_str: self
                .creator_fee_native_str
                .ok_or_else(|| BuildError::missing_field("creator_fee_native_str"))?,
            creator_fee_usd: self
                .creator_fee_usd
                .ok_or_else(|| BuildError::missing_field("creator_fee_usd"))?,
            creator_fee_usd_str: self
                .creator_fee_usd_str
                .ok_or_else(|| BuildError::missing_field("creator_fee_usd_str"))?,
            gas_fee_native: self
                .gas_fee_native
                .ok_or_else(|| BuildError::missing_field("gas_fee_native"))?,
            gas_fee_native_str: self
                .gas_fee_native_str
                .ok_or_else(|| BuildError::missing_field("gas_fee_native_str"))?,
            gas_fee_usd: self
                .gas_fee_usd
                .ok_or_else(|| BuildError::missing_field("gas_fee_usd"))?,
            gas_fee_usd_str: self
                .gas_fee_usd_str
                .ok_or_else(|| BuildError::missing_field("gas_fee_usd_str"))?,
            mev_fee_native: self
                .mev_fee_native
                .ok_or_else(|| BuildError::missing_field("mev_fee_native"))?,
            mev_fee_native_str: self
                .mev_fee_native_str
                .ok_or_else(|| BuildError::missing_field("mev_fee_native_str"))?,
            mev_fee_usd: self
                .mev_fee_usd
                .ok_or_else(|| BuildError::missing_field("mev_fee_usd"))?,
            mev_fee_usd_str: self
                .mev_fee_usd_str
                .ok_or_else(|| BuildError::missing_field("mev_fee_usd_str"))?,
            net_fee_native: self
                .net_fee_native
                .ok_or_else(|| BuildError::missing_field("net_fee_native"))?,
            net_fee_native_str: self
                .net_fee_native_str
                .ok_or_else(|| BuildError::missing_field("net_fee_native_str"))?,
            net_fee_usd: self
                .net_fee_usd
                .ok_or_else(|| BuildError::missing_field("net_fee_usd"))?,
            net_fee_usd_str: self
                .net_fee_usd_str
                .ok_or_else(|| BuildError::missing_field("net_fee_usd_str"))?,
            platform_fee_native: self
                .platform_fee_native
                .ok_or_else(|| BuildError::missing_field("platform_fee_native"))?,
            platform_fee_native_str: self
                .platform_fee_native_str
                .ok_or_else(|| BuildError::missing_field("platform_fee_native_str"))?,
            platform_fee_usd: self
                .platform_fee_usd
                .ok_or_else(|| BuildError::missing_field("platform_fee_usd"))?,
            platform_fee_usd_str: self
                .platform_fee_usd_str
                .ok_or_else(|| BuildError::missing_field("platform_fee_usd_str"))?,
            total_fee_native: self
                .total_fee_native
                .ok_or_else(|| BuildError::missing_field("total_fee_native"))?,
            total_fee_native_str: self
                .total_fee_native_str
                .ok_or_else(|| BuildError::missing_field("total_fee_native_str"))?,
            total_fee_usd: self
                .total_fee_usd
                .ok_or_else(|| BuildError::missing_field("total_fee_usd"))?,
            total_fee_usd_str: self
                .total_fee_usd_str
                .ok_or_else(|| BuildError::missing_field("total_fee_usd_str"))?,
        })
    }
}
