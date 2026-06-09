pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WsTokenStatsTimeframe {
    #[serde(rename = "buyVolPct")]
    #[serde(default)]
    pub buy_vol_pct: String,
    #[serde(rename = "buyVolume")]
    #[serde(default)]
    pub buy_volume: String,
    #[serde(default)]
    pub buys: i64,
    #[serde(rename = "cashbackUsd")]
    #[serde(default)]
    pub cashback_usd: String,
    #[serde(rename = "creatorFeeUsd")]
    #[serde(default)]
    pub creator_fee_usd: String,
    #[serde(rename = "gasFeeUsd")]
    #[serde(default)]
    pub gas_fee_usd: String,
    #[serde(default)]
    pub makers: i64,
    #[serde(rename = "mevFeeUsd")]
    #[serde(default)]
    pub mev_fee_usd: String,
    #[serde(rename = "netVolume")]
    #[serde(default)]
    pub net_volume: String,
    #[serde(rename = "platformFeeUsd")]
    #[serde(default)]
    pub platform_fee_usd: String,
    #[serde(rename = "priceChange")]
    #[serde(default)]
    pub price_change: String,
    #[serde(rename = "sellVolPct")]
    #[serde(default)]
    pub sell_vol_pct: String,
    #[serde(rename = "sellVolume")]
    #[serde(default)]
    pub sell_volume: String,
    #[serde(default)]
    pub sells: i64,
    #[serde(default)]
    pub txns: i64,
    #[serde(default)]
    pub volume: String,
}

impl WsTokenStatsTimeframe {
    pub fn builder() -> WsTokenStatsTimeframeBuilder {
        <WsTokenStatsTimeframeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTokenStatsTimeframeBuilder {
    buy_vol_pct: Option<String>,
    buy_volume: Option<String>,
    buys: Option<i64>,
    cashback_usd: Option<String>,
    creator_fee_usd: Option<String>,
    gas_fee_usd: Option<String>,
    makers: Option<i64>,
    mev_fee_usd: Option<String>,
    net_volume: Option<String>,
    platform_fee_usd: Option<String>,
    price_change: Option<String>,
    sell_vol_pct: Option<String>,
    sell_volume: Option<String>,
    sells: Option<i64>,
    txns: Option<i64>,
    volume: Option<String>,
}

impl WsTokenStatsTimeframeBuilder {
    pub fn buy_vol_pct(mut self, value: impl Into<String>) -> Self {
        self.buy_vol_pct = Some(value.into());
        self
    }

    pub fn buy_volume(mut self, value: impl Into<String>) -> Self {
        self.buy_volume = Some(value.into());
        self
    }

    pub fn buys(mut self, value: i64) -> Self {
        self.buys = Some(value);
        self
    }

    pub fn cashback_usd(mut self, value: impl Into<String>) -> Self {
        self.cashback_usd = Some(value.into());
        self
    }

    pub fn creator_fee_usd(mut self, value: impl Into<String>) -> Self {
        self.creator_fee_usd = Some(value.into());
        self
    }

    pub fn gas_fee_usd(mut self, value: impl Into<String>) -> Self {
        self.gas_fee_usd = Some(value.into());
        self
    }

    pub fn makers(mut self, value: i64) -> Self {
        self.makers = Some(value);
        self
    }

    pub fn mev_fee_usd(mut self, value: impl Into<String>) -> Self {
        self.mev_fee_usd = Some(value.into());
        self
    }

    pub fn net_volume(mut self, value: impl Into<String>) -> Self {
        self.net_volume = Some(value.into());
        self
    }

    pub fn platform_fee_usd(mut self, value: impl Into<String>) -> Self {
        self.platform_fee_usd = Some(value.into());
        self
    }

    pub fn price_change(mut self, value: impl Into<String>) -> Self {
        self.price_change = Some(value.into());
        self
    }

    pub fn sell_vol_pct(mut self, value: impl Into<String>) -> Self {
        self.sell_vol_pct = Some(value.into());
        self
    }

    pub fn sell_volume(mut self, value: impl Into<String>) -> Self {
        self.sell_volume = Some(value.into());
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

    pub fn volume(mut self, value: impl Into<String>) -> Self {
        self.volume = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsTokenStatsTimeframe`].
    /// This method will fail if any of the following fields are not set:
    /// - [`buy_vol_pct`](WsTokenStatsTimeframeBuilder::buy_vol_pct)
    /// - [`buy_volume`](WsTokenStatsTimeframeBuilder::buy_volume)
    /// - [`buys`](WsTokenStatsTimeframeBuilder::buys)
    /// - [`cashback_usd`](WsTokenStatsTimeframeBuilder::cashback_usd)
    /// - [`creator_fee_usd`](WsTokenStatsTimeframeBuilder::creator_fee_usd)
    /// - [`gas_fee_usd`](WsTokenStatsTimeframeBuilder::gas_fee_usd)
    /// - [`makers`](WsTokenStatsTimeframeBuilder::makers)
    /// - [`mev_fee_usd`](WsTokenStatsTimeframeBuilder::mev_fee_usd)
    /// - [`net_volume`](WsTokenStatsTimeframeBuilder::net_volume)
    /// - [`platform_fee_usd`](WsTokenStatsTimeframeBuilder::platform_fee_usd)
    /// - [`price_change`](WsTokenStatsTimeframeBuilder::price_change)
    /// - [`sell_vol_pct`](WsTokenStatsTimeframeBuilder::sell_vol_pct)
    /// - [`sell_volume`](WsTokenStatsTimeframeBuilder::sell_volume)
    /// - [`sells`](WsTokenStatsTimeframeBuilder::sells)
    /// - [`txns`](WsTokenStatsTimeframeBuilder::txns)
    /// - [`volume`](WsTokenStatsTimeframeBuilder::volume)
    pub fn build(self) -> Result<WsTokenStatsTimeframe, BuildError> {
        Ok(WsTokenStatsTimeframe {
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
