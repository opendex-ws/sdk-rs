pub use crate::prelude::*;

/// Common trader snapshot identifying a wallet and its chain, with latest-swap timing and optional current wallet balances.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TraderSnapshotBase {
    /// Chain the trader's wallet is on.
    pub chain: TraderSnapshotBaseChain,
    /// Wallet that funded this one, when it can be attributed. Solana only.
    #[serde(rename = "fundingSource")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub funding_source: Option<FundingSourcePreview>,
    /// Human labels attached to this wallet (empty when unlabeled).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<WalletLabelInfo>>,
    /// Seconds since `latestSwapTimestamp` when the response was built.
    #[serde(rename = "latestSwapAgeSeconds")]
    pub latest_swap_age_seconds: i64,
    /// Latest swap time as Unix epoch milliseconds.
    #[serde(rename = "latestSwapTimestamp")]
    pub latest_swap_timestamp: i64,
    /// Latest swap time as an ISO 8601 timestamp string.
    #[serde(rename = "latestSwapTimestampStr")]
    pub latest_swap_timestamp_str: String,
    /// Address of the trader's wallet.
    #[serde(rename = "walletAddress")]
    pub wallet_address: Address,
    /// Wallet balance in the chain's native currency. Omitted, along with the other balance fields, when the balance cannot be read.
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

impl TraderSnapshotBase {
    pub fn builder() -> TraderSnapshotBaseBuilder {
        <TraderSnapshotBaseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderSnapshotBaseBuilder {
    chain: Option<TraderSnapshotBaseChain>,
    funding_source: Option<FundingSourcePreview>,
    labels: Option<Vec<WalletLabelInfo>>,
    latest_swap_age_seconds: Option<i64>,
    latest_swap_timestamp: Option<i64>,
    latest_swap_timestamp_str: Option<String>,
    wallet_address: Option<Address>,
    wallet_balance_native: Option<f64>,
    wallet_balance_native_str: Option<String>,
    wallet_balance_usd: Option<f64>,
    wallet_balance_usd_str: Option<String>,
}

impl TraderSnapshotBaseBuilder {
    pub fn chain(mut self, value: TraderSnapshotBaseChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn funding_source(mut self, value: FundingSourcePreview) -> Self {
        self.funding_source = Some(value);
        self
    }

    pub fn labels(mut self, value: Vec<WalletLabelInfo>) -> Self {
        self.labels = Some(value);
        self
    }

    pub fn latest_swap_age_seconds(mut self, value: i64) -> Self {
        self.latest_swap_age_seconds = Some(value);
        self
    }

    pub fn latest_swap_timestamp(mut self, value: i64) -> Self {
        self.latest_swap_timestamp = Some(value);
        self
    }

    pub fn latest_swap_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.latest_swap_timestamp_str = Some(value.into());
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

    /// Consumes the builder and constructs a [`TraderSnapshotBase`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](TraderSnapshotBaseBuilder::chain)
    /// - [`latest_swap_age_seconds`](TraderSnapshotBaseBuilder::latest_swap_age_seconds)
    /// - [`latest_swap_timestamp`](TraderSnapshotBaseBuilder::latest_swap_timestamp)
    /// - [`latest_swap_timestamp_str`](TraderSnapshotBaseBuilder::latest_swap_timestamp_str)
    /// - [`wallet_address`](TraderSnapshotBaseBuilder::wallet_address)
    pub fn build(self) -> Result<TraderSnapshotBase, BuildError> {
        Ok(TraderSnapshotBase {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            funding_source: self.funding_source,
            labels: self.labels,
            latest_swap_age_seconds: self
                .latest_swap_age_seconds
                .ok_or_else(|| BuildError::missing_field("latest_swap_age_seconds"))?,
            latest_swap_timestamp: self
                .latest_swap_timestamp
                .ok_or_else(|| BuildError::missing_field("latest_swap_timestamp"))?,
            latest_swap_timestamp_str: self
                .latest_swap_timestamp_str
                .ok_or_else(|| BuildError::missing_field("latest_swap_timestamp_str"))?,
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
