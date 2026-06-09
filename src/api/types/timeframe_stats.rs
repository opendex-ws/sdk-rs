pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TimeframeStats {
    #[serde(rename = "buyVolPct")]
    #[serde(default)]
    pub buy_vol_pct: StringEncodedDecimal,
    #[serde(rename = "buyVolume")]
    #[serde(default)]
    pub buy_volume: StringEncodedDecimal,
    #[serde(default)]
    pub buys: i64,
    #[serde(rename = "cashbackUsd")]
    #[serde(default)]
    pub cashback_usd: StringEncodedDecimal,
    #[serde(rename = "creatorFeeUsd")]
    #[serde(default)]
    pub creator_fee_usd: StringEncodedDecimal,
    #[serde(rename = "gasFeeUsd")]
    #[serde(default)]
    pub gas_fee_usd: StringEncodedDecimal,
    #[serde(default)]
    pub makers: i64,
    #[serde(rename = "mevFeeUsd")]
    #[serde(default)]
    pub mev_fee_usd: StringEncodedDecimal,
    #[serde(rename = "netVolume")]
    #[serde(default)]
    pub net_volume: StringEncodedDecimal,
    #[serde(rename = "platformFeeUsd")]
    #[serde(default)]
    pub platform_fee_usd: StringEncodedDecimal,
    #[serde(rename = "priceChange")]
    #[serde(default)]
    pub price_change: StringEncodedDecimal,
    #[serde(rename = "sellVolPct")]
    #[serde(default)]
    pub sell_vol_pct: StringEncodedDecimal,
    #[serde(rename = "sellVolume")]
    #[serde(default)]
    pub sell_volume: StringEncodedDecimal,
    #[serde(default)]
    pub sells: i64,
    #[serde(default)]
    pub txns: i64,
    #[serde(default)]
    pub volume: StringEncodedDecimal,
}

impl TimeframeStats {
    pub fn builder() -> TimeframeStatsBuilder {
        <TimeframeStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimeframeStatsBuilder {
    buy_vol_pct: Option<StringEncodedDecimal>,
    buy_volume: Option<StringEncodedDecimal>,
    buys: Option<i64>,
    cashback_usd: Option<StringEncodedDecimal>,
    creator_fee_usd: Option<StringEncodedDecimal>,
    gas_fee_usd: Option<StringEncodedDecimal>,
    makers: Option<i64>,
    mev_fee_usd: Option<StringEncodedDecimal>,
    net_volume: Option<StringEncodedDecimal>,
    platform_fee_usd: Option<StringEncodedDecimal>,
    price_change: Option<StringEncodedDecimal>,
    sell_vol_pct: Option<StringEncodedDecimal>,
    sell_volume: Option<StringEncodedDecimal>,
    sells: Option<i64>,
    txns: Option<i64>,
    volume: Option<StringEncodedDecimal>,
}

impl TimeframeStatsBuilder {
    pub fn buy_vol_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.buy_vol_pct = Some(value);
        self
    }

    pub fn buy_volume(mut self, value: StringEncodedDecimal) -> Self {
        self.buy_volume = Some(value);
        self
    }

    pub fn buys(mut self, value: i64) -> Self {
        self.buys = Some(value);
        self
    }

    pub fn cashback_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.cashback_usd = Some(value);
        self
    }

    pub fn creator_fee_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.creator_fee_usd = Some(value);
        self
    }

    pub fn gas_fee_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.gas_fee_usd = Some(value);
        self
    }

    pub fn makers(mut self, value: i64) -> Self {
        self.makers = Some(value);
        self
    }

    pub fn mev_fee_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.mev_fee_usd = Some(value);
        self
    }

    pub fn net_volume(mut self, value: StringEncodedDecimal) -> Self {
        self.net_volume = Some(value);
        self
    }

    pub fn platform_fee_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.platform_fee_usd = Some(value);
        self
    }

    pub fn price_change(mut self, value: StringEncodedDecimal) -> Self {
        self.price_change = Some(value);
        self
    }

    pub fn sell_vol_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.sell_vol_pct = Some(value);
        self
    }

    pub fn sell_volume(mut self, value: StringEncodedDecimal) -> Self {
        self.sell_volume = Some(value);
        self
    }

    pub fn sells(mut self, value: i64) -> Self {
        self.sells = Some(value);
        self
    }

    pub fn txns(mut self, value: i64) -> Self {
        self.txns = Some(value);
        self
    }

    pub fn volume(mut self, value: StringEncodedDecimal) -> Self {
        self.volume = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TimeframeStats`].
    /// This method will fail if any of the following fields are not set:
    /// - [`buy_vol_pct`](TimeframeStatsBuilder::buy_vol_pct)
    /// - [`buy_volume`](TimeframeStatsBuilder::buy_volume)
    /// - [`buys`](TimeframeStatsBuilder::buys)
    /// - [`cashback_usd`](TimeframeStatsBuilder::cashback_usd)
    /// - [`creator_fee_usd`](TimeframeStatsBuilder::creator_fee_usd)
    /// - [`gas_fee_usd`](TimeframeStatsBuilder::gas_fee_usd)
    /// - [`makers`](TimeframeStatsBuilder::makers)
    /// - [`mev_fee_usd`](TimeframeStatsBuilder::mev_fee_usd)
    /// - [`net_volume`](TimeframeStatsBuilder::net_volume)
    /// - [`platform_fee_usd`](TimeframeStatsBuilder::platform_fee_usd)
    /// - [`price_change`](TimeframeStatsBuilder::price_change)
    /// - [`sell_vol_pct`](TimeframeStatsBuilder::sell_vol_pct)
    /// - [`sell_volume`](TimeframeStatsBuilder::sell_volume)
    /// - [`sells`](TimeframeStatsBuilder::sells)
    /// - [`txns`](TimeframeStatsBuilder::txns)
    /// - [`volume`](TimeframeStatsBuilder::volume)
    pub fn build(self) -> Result<TimeframeStats, BuildError> {
        Ok(TimeframeStats {
            buy_vol_pct: self
                .buy_vol_pct
                .ok_or_else(|| BuildError::missing_field("buy_vol_pct"))?,
            buy_volume: self
                .buy_volume
                .ok_or_else(|| BuildError::missing_field("buy_volume"))?,
            buys: self.buys.ok_or_else(|| BuildError::missing_field("buys"))?,
            cashback_usd: self
                .cashback_usd
                .ok_or_else(|| BuildError::missing_field("cashback_usd"))?,
            creator_fee_usd: self
                .creator_fee_usd
                .ok_or_else(|| BuildError::missing_field("creator_fee_usd"))?,
            gas_fee_usd: self
                .gas_fee_usd
                .ok_or_else(|| BuildError::missing_field("gas_fee_usd"))?,
            makers: self
                .makers
                .ok_or_else(|| BuildError::missing_field("makers"))?,
            mev_fee_usd: self
                .mev_fee_usd
                .ok_or_else(|| BuildError::missing_field("mev_fee_usd"))?,
            net_volume: self
                .net_volume
                .ok_or_else(|| BuildError::missing_field("net_volume"))?,
            platform_fee_usd: self
                .platform_fee_usd
                .ok_or_else(|| BuildError::missing_field("platform_fee_usd"))?,
            price_change: self
                .price_change
                .ok_or_else(|| BuildError::missing_field("price_change"))?,
            sell_vol_pct: self
                .sell_vol_pct
                .ok_or_else(|| BuildError::missing_field("sell_vol_pct"))?,
            sell_volume: self
                .sell_volume
                .ok_or_else(|| BuildError::missing_field("sell_volume"))?,
            sells: self
                .sells
                .ok_or_else(|| BuildError::missing_field("sells"))?,
            txns: self.txns.ok_or_else(|| BuildError::missing_field("txns"))?,
            volume: self
                .volume
                .ok_or_else(|| BuildError::missing_field("volume"))?,
        })
    }
}
