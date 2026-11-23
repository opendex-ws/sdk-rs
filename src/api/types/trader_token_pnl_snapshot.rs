pub use crate::prelude::*;

/// Snapshot of a trader wallet’s token profit-and-loss data for a selected chain and time range, including the wallet address, cumulative PnL sparkline, and available wallet balances.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TraderTokenPnlSnapshot {
    /// Chain used for this snapshot.
    pub chain: TraderTokenPnlSnapshotChain,
    /// Human labels attached to this wallet (empty when unlabeled).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<WalletLabelInfo>>,
    /// Daily cumulative PnL in USD over the selected range.
    #[serde(rename = "pnlSparkline")]
    pub pnl_sparkline: TraderPnlSparkline,
    /// Token-PnL history period represented by this snapshot.
    #[serde(rename = "timeRange")]
    pub time_range: TraderTokenPnlSnapshotTimeRange,
    /// Address of the wallet.
    #[serde(rename = "walletAddress")]
    pub wallet_address: Address,
    /// Wallet balance in the chain's native asset. Omitted, along with the other balance fields, when the balance cannot be read.
    #[serde(rename = "walletBalanceNative")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub wallet_balance_native: Option<f64>,
    /// Exact decimal string for `walletBalanceNative`.
    #[serde(rename = "walletBalanceNativeStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_balance_native_str: Option<String>,
    /// Wallet balance converted to USD. Reports 0 when no native price is available.
    #[serde(rename = "walletBalanceUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub wallet_balance_usd: Option<f64>,
    /// Exact decimal string for `walletBalanceUsd`.
    #[serde(rename = "walletBalanceUsdStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_balance_usd_str: Option<String>,
}

impl TraderTokenPnlSnapshot {
    pub fn builder() -> TraderTokenPnlSnapshotBuilder {
        <TraderTokenPnlSnapshotBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderTokenPnlSnapshotBuilder {
    chain: Option<TraderTokenPnlSnapshotChain>,
    labels: Option<Vec<WalletLabelInfo>>,
    pnl_sparkline: Option<TraderPnlSparkline>,
    time_range: Option<TraderTokenPnlSnapshotTimeRange>,
    wallet_address: Option<Address>,
    wallet_balance_native: Option<f64>,
    wallet_balance_native_str: Option<String>,
    wallet_balance_usd: Option<f64>,
    wallet_balance_usd_str: Option<String>,
}

impl TraderTokenPnlSnapshotBuilder {
    pub fn chain(mut self, value: TraderTokenPnlSnapshotChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn labels(mut self, value: Vec<WalletLabelInfo>) -> Self {
        self.labels = Some(value);
        self
    }

    pub fn pnl_sparkline(mut self, value: TraderPnlSparkline) -> Self {
        self.pnl_sparkline = Some(value);
        self
    }

    pub fn time_range(mut self, value: TraderTokenPnlSnapshotTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    pub fn wallet_balance_native(mut self, value: f64) -> Self {
        self.wallet_balance_native = Some(value);
        self
    }

    pub fn wallet_balance_native_str(mut self, value: impl Into<String>) -> Self {
        self.wallet_balance_native_str = Some(value.into());
        self
    }

    pub fn wallet_balance_usd(mut self, value: f64) -> Self {
        self.wallet_balance_usd = Some(value);
        self
    }

    pub fn wallet_balance_usd_str(mut self, value: impl Into<String>) -> Self {
        self.wallet_balance_usd_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TraderTokenPnlSnapshot`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](TraderTokenPnlSnapshotBuilder::chain)
    /// - [`pnl_sparkline`](TraderTokenPnlSnapshotBuilder::pnl_sparkline)
    /// - [`time_range`](TraderTokenPnlSnapshotBuilder::time_range)
    /// - [`wallet_address`](TraderTokenPnlSnapshotBuilder::wallet_address)
    pub fn build(self) -> Result<TraderTokenPnlSnapshot, BuildError> {
        Ok(TraderTokenPnlSnapshot {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            labels: self.labels,
            pnl_sparkline: self
                .pnl_sparkline
                .ok_or_else(|| BuildError::missing_field("pnl_sparkline"))?,
            time_range: self
                .time_range
                .ok_or_else(|| BuildError::missing_field("time_range"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
            wallet_balance_native: self.wallet_balance_native,
            wallet_balance_native_str: self.wallet_balance_native_str,
            wallet_balance_usd: self.wallet_balance_usd,
            wallet_balance_usd_str: self.wallet_balance_usd_str,
        })
    }
}
