pub use crate::prelude::*;

/// Feed-wide fee totals. These aggregate across every token in the result set,
/// which can span multiple chains, so there is no single native token to
/// denominate them in. Only USD values are exposed (unlike per-token
/// `TokenMarketFeeTotals`, which carries a native representation).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ScannerFeedFeeTotals {
    /// Cashback credited back to traders across the feed, in USD.
    #[serde(rename = "cashbackUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub cashback_usd: f64,
    /// Exact decimal string for `cashbackUsd`.
    #[serde(rename = "cashbackUsdStr")]
    pub cashback_usd_str: String,
    /// Fees paid to token creators across the feed, in USD.
    #[serde(rename = "creatorFeeUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub creator_fee_usd: f64,
    /// Exact decimal string for `creatorFeeUsd`.
    #[serde(rename = "creatorFeeUsdStr")]
    pub creator_fee_usd_str: String,
    /// Network gas fees across the feed, in USD.
    #[serde(rename = "gasFeeUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub gas_fee_usd: f64,
    /// Exact decimal string for `gasFeeUsd`.
    #[serde(rename = "gasFeeUsdStr")]
    pub gas_fee_usd_str: String,
    /// Fees paid for MEV protection across the feed, in USD.
    #[serde(rename = "mevFeeUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub mev_fee_usd: f64,
    /// Exact decimal string for `mevFeeUsd`.
    #[serde(rename = "mevFeeUsdStr")]
    pub mev_fee_usd_str: String,
    /// Same value as `totalFeeUsd` in these totals.
    #[serde(rename = "netFeeUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub net_fee_usd: f64,
    /// Exact decimal string for `netFeeUsd`.
    #[serde(rename = "netFeeUsdStr")]
    pub net_fee_usd_str: String,
    /// Fees charged by the platform across the feed, in USD.
    #[serde(rename = "platformFeeUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub platform_fee_usd: f64,
    /// Exact decimal string for `platformFeeUsd`.
    #[serde(rename = "platformFeeUsdStr")]
    pub platform_fee_usd_str: String,
    /// Gas, MEV, platform, creator, and cashback amounts added together, in USD.
    #[serde(rename = "totalFeeUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub total_fee_usd: f64,
    /// Exact decimal string for `totalFeeUsd`.
    #[serde(rename = "totalFeeUsdStr")]
    pub total_fee_usd_str: String,
}

impl ScannerFeedFeeTotals {
    pub fn builder() -> ScannerFeedFeeTotalsBuilder {
        <ScannerFeedFeeTotalsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerFeedFeeTotalsBuilder {
    cashback_usd: Option<f64>,
    cashback_usd_str: Option<String>,
    creator_fee_usd: Option<f64>,
    creator_fee_usd_str: Option<String>,
    gas_fee_usd: Option<f64>,
    gas_fee_usd_str: Option<String>,
    mev_fee_usd: Option<f64>,
    mev_fee_usd_str: Option<String>,
    net_fee_usd: Option<f64>,
    net_fee_usd_str: Option<String>,
    platform_fee_usd: Option<f64>,
    platform_fee_usd_str: Option<String>,
    total_fee_usd: Option<f64>,
    total_fee_usd_str: Option<String>,
}

impl ScannerFeedFeeTotalsBuilder {
    pub fn cashback_usd(mut self, value: f64) -> Self {
        self.cashback_usd = Some(value);
        self
    }

    pub fn cashback_usd_str(mut self, value: impl Into<String>) -> Self {
        self.cashback_usd_str = Some(value.into());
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

    pub fn gas_fee_usd(mut self, value: f64) -> Self {
        self.gas_fee_usd = Some(value);
        self
    }

    pub fn gas_fee_usd_str(mut self, value: impl Into<String>) -> Self {
        self.gas_fee_usd_str = Some(value.into());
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

    pub fn net_fee_usd(mut self, value: f64) -> Self {
        self.net_fee_usd = Some(value);
        self
    }

    pub fn net_fee_usd_str(mut self, value: impl Into<String>) -> Self {
        self.net_fee_usd_str = Some(value.into());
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

    pub fn total_fee_usd(mut self, value: f64) -> Self {
        self.total_fee_usd = Some(value);
        self
    }

    pub fn total_fee_usd_str(mut self, value: impl Into<String>) -> Self {
        self.total_fee_usd_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ScannerFeedFeeTotals`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cashback_usd`](ScannerFeedFeeTotalsBuilder::cashback_usd)
    /// - [`cashback_usd_str`](ScannerFeedFeeTotalsBuilder::cashback_usd_str)
    /// - [`creator_fee_usd`](ScannerFeedFeeTotalsBuilder::creator_fee_usd)
    /// - [`creator_fee_usd_str`](ScannerFeedFeeTotalsBuilder::creator_fee_usd_str)
    /// - [`gas_fee_usd`](ScannerFeedFeeTotalsBuilder::gas_fee_usd)
    /// - [`gas_fee_usd_str`](ScannerFeedFeeTotalsBuilder::gas_fee_usd_str)
    /// - [`mev_fee_usd`](ScannerFeedFeeTotalsBuilder::mev_fee_usd)
    /// - [`mev_fee_usd_str`](ScannerFeedFeeTotalsBuilder::mev_fee_usd_str)
    /// - [`net_fee_usd`](ScannerFeedFeeTotalsBuilder::net_fee_usd)
    /// - [`net_fee_usd_str`](ScannerFeedFeeTotalsBuilder::net_fee_usd_str)
    /// - [`platform_fee_usd`](ScannerFeedFeeTotalsBuilder::platform_fee_usd)
    /// - [`platform_fee_usd_str`](ScannerFeedFeeTotalsBuilder::platform_fee_usd_str)
    /// - [`total_fee_usd`](ScannerFeedFeeTotalsBuilder::total_fee_usd)
    /// - [`total_fee_usd_str`](ScannerFeedFeeTotalsBuilder::total_fee_usd_str)
    pub fn build(self) -> Result<ScannerFeedFeeTotals, BuildError> {
        Ok(ScannerFeedFeeTotals {
            cashback_usd: self
                .cashback_usd
                .ok_or_else(|| BuildError::missing_field("cashback_usd"))?,
            cashback_usd_str: self
                .cashback_usd_str
                .ok_or_else(|| BuildError::missing_field("cashback_usd_str"))?,
            creator_fee_usd: self
                .creator_fee_usd
                .ok_or_else(|| BuildError::missing_field("creator_fee_usd"))?,
            creator_fee_usd_str: self
                .creator_fee_usd_str
                .ok_or_else(|| BuildError::missing_field("creator_fee_usd_str"))?,
            gas_fee_usd: self
                .gas_fee_usd
                .ok_or_else(|| BuildError::missing_field("gas_fee_usd"))?,
            gas_fee_usd_str: self
                .gas_fee_usd_str
                .ok_or_else(|| BuildError::missing_field("gas_fee_usd_str"))?,
            mev_fee_usd: self
                .mev_fee_usd
                .ok_or_else(|| BuildError::missing_field("mev_fee_usd"))?,
            mev_fee_usd_str: self
                .mev_fee_usd_str
                .ok_or_else(|| BuildError::missing_field("mev_fee_usd_str"))?,
            net_fee_usd: self
                .net_fee_usd
                .ok_or_else(|| BuildError::missing_field("net_fee_usd"))?,
            net_fee_usd_str: self
                .net_fee_usd_str
                .ok_or_else(|| BuildError::missing_field("net_fee_usd_str"))?,
            platform_fee_usd: self
                .platform_fee_usd
                .ok_or_else(|| BuildError::missing_field("platform_fee_usd"))?,
            platform_fee_usd_str: self
                .platform_fee_usd_str
                .ok_or_else(|| BuildError::missing_field("platform_fee_usd_str"))?,
            total_fee_usd: self
                .total_fee_usd
                .ok_or_else(|| BuildError::missing_field("total_fee_usd"))?,
            total_fee_usd_str: self
                .total_fee_usd_str
                .ok_or_else(|| BuildError::missing_field("total_fee_usd_str"))?,
        })
    }
}
