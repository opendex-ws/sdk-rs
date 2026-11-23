pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MarketOverviewActivity {
    #[serde(rename = "buyTransactions")]
    pub buy_transactions: MarketOverviewCountSeries,
    #[serde(rename = "buyVolumeUsd")]
    pub buy_volume_usd: MarketOverviewDecimalSeries,
    #[serde(rename = "buyVolumeUsdChangePct")]
    pub buy_volume_usd_change_pct: MarketOverviewChangeSeries,
    #[serde(rename = "sellTransactions")]
    pub sell_transactions: MarketOverviewCountSeries,
    #[serde(rename = "sellVolumeUsd")]
    pub sell_volume_usd: MarketOverviewDecimalSeries,
    #[serde(rename = "sellVolumeUsdChangePct")]
    pub sell_volume_usd_change_pct: MarketOverviewChangeSeries,
    /// Approximate unique-wallet count. The estimator has about 6.5% expected error.
    pub traders: MarketOverviewCountSeries,
    #[serde(rename = "tradersChangePct")]
    pub traders_change_pct: MarketOverviewChangeSeries,
    /// Swap-event counts, split into buys and sells below.
    pub transactions: MarketOverviewCountSeries,
    #[serde(rename = "transactionsChangePct")]
    pub transactions_change_pct: MarketOverviewChangeSeries,
    /// Buy volume plus sell volume, in USD.
    #[serde(rename = "volumeUsd")]
    pub volume_usd: MarketOverviewDecimalSeries,
    #[serde(rename = "volumeUsdChangePct")]
    pub volume_usd_change_pct: MarketOverviewChangeSeries,
}

impl MarketOverviewActivity {
    pub fn builder() -> MarketOverviewActivityBuilder {
        <MarketOverviewActivityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewActivityBuilder {
    buy_transactions: Option<MarketOverviewCountSeries>,
    buy_volume_usd: Option<MarketOverviewDecimalSeries>,
    buy_volume_usd_change_pct: Option<MarketOverviewChangeSeries>,
    sell_transactions: Option<MarketOverviewCountSeries>,
    sell_volume_usd: Option<MarketOverviewDecimalSeries>,
    sell_volume_usd_change_pct: Option<MarketOverviewChangeSeries>,
    traders: Option<MarketOverviewCountSeries>,
    traders_change_pct: Option<MarketOverviewChangeSeries>,
    transactions: Option<MarketOverviewCountSeries>,
    transactions_change_pct: Option<MarketOverviewChangeSeries>,
    volume_usd: Option<MarketOverviewDecimalSeries>,
    volume_usd_change_pct: Option<MarketOverviewChangeSeries>,
}

impl MarketOverviewActivityBuilder {
    pub fn buy_transactions(mut self, value: MarketOverviewCountSeries) -> Self {
        self.buy_transactions = Some(value);
        self
    }

    pub fn buy_volume_usd(mut self, value: MarketOverviewDecimalSeries) -> Self {
        self.buy_volume_usd = Some(value);
        self
    }

    pub fn buy_volume_usd_change_pct(mut self, value: MarketOverviewChangeSeries) -> Self {
        self.buy_volume_usd_change_pct = Some(value);
        self
    }

    pub fn sell_transactions(mut self, value: MarketOverviewCountSeries) -> Self {
        self.sell_transactions = Some(value);
        self
    }

    pub fn sell_volume_usd(mut self, value: MarketOverviewDecimalSeries) -> Self {
        self.sell_volume_usd = Some(value);
        self
    }

    pub fn sell_volume_usd_change_pct(mut self, value: MarketOverviewChangeSeries) -> Self {
        self.sell_volume_usd_change_pct = Some(value);
        self
    }

    pub fn traders(mut self, value: MarketOverviewCountSeries) -> Self {
        self.traders = Some(value);
        self
    }

    pub fn traders_change_pct(mut self, value: MarketOverviewChangeSeries) -> Self {
        self.traders_change_pct = Some(value);
        self
    }

    pub fn transactions(mut self, value: MarketOverviewCountSeries) -> Self {
        self.transactions = Some(value);
        self
    }

    pub fn transactions_change_pct(mut self, value: MarketOverviewChangeSeries) -> Self {
        self.transactions_change_pct = Some(value);
        self
    }

    pub fn volume_usd(mut self, value: MarketOverviewDecimalSeries) -> Self {
        self.volume_usd = Some(value);
        self
    }

    pub fn volume_usd_change_pct(mut self, value: MarketOverviewChangeSeries) -> Self {
        self.volume_usd_change_pct = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewActivity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`buy_transactions`](MarketOverviewActivityBuilder::buy_transactions)
    /// - [`buy_volume_usd`](MarketOverviewActivityBuilder::buy_volume_usd)
    /// - [`buy_volume_usd_change_pct`](MarketOverviewActivityBuilder::buy_volume_usd_change_pct)
    /// - [`sell_transactions`](MarketOverviewActivityBuilder::sell_transactions)
    /// - [`sell_volume_usd`](MarketOverviewActivityBuilder::sell_volume_usd)
    /// - [`sell_volume_usd_change_pct`](MarketOverviewActivityBuilder::sell_volume_usd_change_pct)
    /// - [`traders`](MarketOverviewActivityBuilder::traders)
    /// - [`traders_change_pct`](MarketOverviewActivityBuilder::traders_change_pct)
    /// - [`transactions`](MarketOverviewActivityBuilder::transactions)
    /// - [`transactions_change_pct`](MarketOverviewActivityBuilder::transactions_change_pct)
    /// - [`volume_usd`](MarketOverviewActivityBuilder::volume_usd)
    /// - [`volume_usd_change_pct`](MarketOverviewActivityBuilder::volume_usd_change_pct)
    pub fn build(self) -> Result<MarketOverviewActivity, BuildError> {
        Ok(MarketOverviewActivity {
            buy_transactions: self
                .buy_transactions
                .ok_or_else(|| BuildError::missing_field("buy_transactions"))?,
            buy_volume_usd: self
                .buy_volume_usd
                .ok_or_else(|| BuildError::missing_field("buy_volume_usd"))?,
            buy_volume_usd_change_pct: self
                .buy_volume_usd_change_pct
                .ok_or_else(|| BuildError::missing_field("buy_volume_usd_change_pct"))?,
            sell_transactions: self
                .sell_transactions
                .ok_or_else(|| BuildError::missing_field("sell_transactions"))?,
            sell_volume_usd: self
                .sell_volume_usd
                .ok_or_else(|| BuildError::missing_field("sell_volume_usd"))?,
            sell_volume_usd_change_pct: self
                .sell_volume_usd_change_pct
                .ok_or_else(|| BuildError::missing_field("sell_volume_usd_change_pct"))?,
            traders: self
                .traders
                .ok_or_else(|| BuildError::missing_field("traders"))?,
            traders_change_pct: self
                .traders_change_pct
                .ok_or_else(|| BuildError::missing_field("traders_change_pct"))?,
            transactions: self
                .transactions
                .ok_or_else(|| BuildError::missing_field("transactions"))?,
            transactions_change_pct: self
                .transactions_change_pct
                .ok_or_else(|| BuildError::missing_field("transactions_change_pct"))?,
            volume_usd: self
                .volume_usd
                .ok_or_else(|| BuildError::missing_field("volume_usd"))?,
            volume_usd_change_pct: self
                .volume_usd_change_pct
                .ok_or_else(|| BuildError::missing_field("volume_usd_change_pct"))?,
        })
    }
}
