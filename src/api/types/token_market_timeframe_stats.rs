pub use crate::prelude::*;

/// Rolling market statistics for a timeframe, including price change, USD trading volumes, activity counts, distinct trader count, and fee totals.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenMarketTimeframeStats {
    /// Buy volume in USD over the window.
    #[serde(rename = "buyVolume")]
    #[serde(with = "crate::core::number_serializers")]
    pub buy_volume: f64,
    /// Buy share of volume over the window, from 0 to 100.
    #[serde(rename = "buyVolumePct")]
    #[serde(with = "crate::core::number_serializers")]
    pub buy_volume_pct: f64,
    /// Exact decimal string for `buyVolume`.
    #[serde(rename = "buyVolumeStr")]
    pub buy_volume_str: String,
    /// Number of buys over the window.
    pub buys: i64,
    /// Fees paid over the window, broken down by kind.
    pub fees: TokenMarketFeeTotals,
    /// Buy volume minus sell volume over the window, in USD.
    #[serde(rename = "netVolume")]
    #[serde(with = "crate::core::number_serializers")]
    pub net_volume: f64,
    /// Exact decimal string for `netVolume`.
    #[serde(rename = "netVolumeStr")]
    pub net_volume_str: String,
    /// Change in token price over the window.
    #[serde(rename = "priceChangePct")]
    #[serde(with = "crate::core::number_serializers")]
    pub price_change_pct: f64,
    /// Sell volume in USD over the window.
    #[serde(rename = "sellVolume")]
    #[serde(with = "crate::core::number_serializers")]
    pub sell_volume: f64,
    /// Sell share of volume over the window, from 0 to 100.
    #[serde(rename = "sellVolumePct")]
    #[serde(with = "crate::core::number_serializers")]
    pub sell_volume_pct: f64,
    /// Exact decimal string for `sellVolume`.
    #[serde(rename = "sellVolumeStr")]
    pub sell_volume_str: String,
    /// Number of sells over the window.
    pub sells: i64,
    /// Number of distinct wallets that traded over the window.
    pub traders: i64,
    /// Buys plus sells over the window.
    pub transactions: i64,
    /// Total volume in USD over the window.
    #[serde(with = "crate::core::number_serializers")]
    pub volume: f64,
    /// Exact decimal string for `volume`.
    #[serde(rename = "volumeStr")]
    pub volume_str: String,
}

impl TokenMarketTimeframeStats {
    pub fn builder() -> TokenMarketTimeframeStatsBuilder {
        <TokenMarketTimeframeStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketTimeframeStatsBuilder {
    buy_volume: Option<f64>,
    buy_volume_pct: Option<f64>,
    buy_volume_str: Option<String>,
    buys: Option<i64>,
    fees: Option<TokenMarketFeeTotals>,
    net_volume: Option<f64>,
    net_volume_str: Option<String>,
    price_change_pct: Option<f64>,
    sell_volume: Option<f64>,
    sell_volume_pct: Option<f64>,
    sell_volume_str: Option<String>,
    sells: Option<i64>,
    traders: Option<i64>,
    transactions: Option<i64>,
    volume: Option<f64>,
    volume_str: Option<String>,
}

impl TokenMarketTimeframeStatsBuilder {
    pub fn buy_volume(mut self, value: f64) -> Self {
        self.buy_volume = Some(value);
        self
    }

    pub fn buy_volume_pct(mut self, value: f64) -> Self {
        self.buy_volume_pct = Some(value);
        self
    }

    pub fn buy_volume_str(mut self, value: impl Into<String>) -> Self {
        self.buy_volume_str = Some(value.into());
        self
    }

    pub fn buys(mut self, value: i64) -> Self {
        self.buys = Some(value);
        self
    }

    pub fn fees(mut self, value: TokenMarketFeeTotals) -> Self {
        self.fees = Some(value);
        self
    }

    pub fn net_volume(mut self, value: f64) -> Self {
        self.net_volume = Some(value);
        self
    }

    pub fn net_volume_str(mut self, value: impl Into<String>) -> Self {
        self.net_volume_str = Some(value.into());
        self
    }

    pub fn price_change_pct(mut self, value: f64) -> Self {
        self.price_change_pct = Some(value);
        self
    }

    pub fn sell_volume(mut self, value: f64) -> Self {
        self.sell_volume = Some(value);
        self
    }

    pub fn sell_volume_pct(mut self, value: f64) -> Self {
        self.sell_volume_pct = Some(value);
        self
    }

    pub fn sell_volume_str(mut self, value: impl Into<String>) -> Self {
        self.sell_volume_str = Some(value.into());
        self
    }

    pub fn sells(mut self, value: i64) -> Self {
        self.sells = Some(value);
        self
    }

    pub fn traders(mut self, value: i64) -> Self {
        self.traders = Some(value);
        self
    }

    pub fn transactions(mut self, value: i64) -> Self {
        self.transactions = Some(value);
        self
    }

    pub fn volume(mut self, value: f64) -> Self {
        self.volume = Some(value);
        self
    }

    pub fn volume_str(mut self, value: impl Into<String>) -> Self {
        self.volume_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketTimeframeStats`].
    /// This method will fail if any of the following fields are not set:
    /// - [`buy_volume`](TokenMarketTimeframeStatsBuilder::buy_volume)
    /// - [`buy_volume_pct`](TokenMarketTimeframeStatsBuilder::buy_volume_pct)
    /// - [`buy_volume_str`](TokenMarketTimeframeStatsBuilder::buy_volume_str)
    /// - [`buys`](TokenMarketTimeframeStatsBuilder::buys)
    /// - [`fees`](TokenMarketTimeframeStatsBuilder::fees)
    /// - [`net_volume`](TokenMarketTimeframeStatsBuilder::net_volume)
    /// - [`net_volume_str`](TokenMarketTimeframeStatsBuilder::net_volume_str)
    /// - [`price_change_pct`](TokenMarketTimeframeStatsBuilder::price_change_pct)
    /// - [`sell_volume`](TokenMarketTimeframeStatsBuilder::sell_volume)
    /// - [`sell_volume_pct`](TokenMarketTimeframeStatsBuilder::sell_volume_pct)
    /// - [`sell_volume_str`](TokenMarketTimeframeStatsBuilder::sell_volume_str)
    /// - [`sells`](TokenMarketTimeframeStatsBuilder::sells)
    /// - [`traders`](TokenMarketTimeframeStatsBuilder::traders)
    /// - [`transactions`](TokenMarketTimeframeStatsBuilder::transactions)
    /// - [`volume`](TokenMarketTimeframeStatsBuilder::volume)
    /// - [`volume_str`](TokenMarketTimeframeStatsBuilder::volume_str)
    pub fn build(self) -> Result<TokenMarketTimeframeStats, BuildError> {
        Ok(TokenMarketTimeframeStats {
            buy_volume: self
                .buy_volume
                .ok_or_else(|| BuildError::missing_field("buy_volume"))?,
            buy_volume_pct: self
                .buy_volume_pct
                .ok_or_else(|| BuildError::missing_field("buy_volume_pct"))?,
            buy_volume_str: self
                .buy_volume_str
                .ok_or_else(|| BuildError::missing_field("buy_volume_str"))?,
            buys: self.buys.ok_or_else(|| BuildError::missing_field("buys"))?,
            fees: self.fees.ok_or_else(|| BuildError::missing_field("fees"))?,
            net_volume: self
                .net_volume
                .ok_or_else(|| BuildError::missing_field("net_volume"))?,
            net_volume_str: self
                .net_volume_str
                .ok_or_else(|| BuildError::missing_field("net_volume_str"))?,
            price_change_pct: self
                .price_change_pct
                .ok_or_else(|| BuildError::missing_field("price_change_pct"))?,
            sell_volume: self
                .sell_volume
                .ok_or_else(|| BuildError::missing_field("sell_volume"))?,
            sell_volume_pct: self
                .sell_volume_pct
                .ok_or_else(|| BuildError::missing_field("sell_volume_pct"))?,
            sell_volume_str: self
                .sell_volume_str
                .ok_or_else(|| BuildError::missing_field("sell_volume_str"))?,
            sells: self
                .sells
                .ok_or_else(|| BuildError::missing_field("sells"))?,
            traders: self
                .traders
                .ok_or_else(|| BuildError::missing_field("traders"))?,
            transactions: self
                .transactions
                .ok_or_else(|| BuildError::missing_field("transactions"))?,
            volume: self
                .volume
                .ok_or_else(|| BuildError::missing_field("volume"))?,
            volume_str: self
                .volume_str
                .ok_or_else(|| BuildError::missing_field("volume_str"))?,
        })
    }
}
