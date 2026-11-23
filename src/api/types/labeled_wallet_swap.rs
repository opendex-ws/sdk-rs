pub use crate::prelude::*;

/// One swap made by a labeled wallet.
/// The WebSocket delivers these in batches: one frame per subscription per
/// swaps tick, carrying every swap that matched in that tick, **oldest first**.
/// A tick is 200ms, so a frame arrives at most five times a second and a batch
/// has no fixed size. `GET /v2/wallets/feed` returns the same items **newest
/// first**.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LabeledWalletSwap {
    /// Age in seconds at serialization time.
    #[serde(rename = "ageSeconds")]
    pub age_seconds: i64,
    /// What the swap was worth. `minUsd` and `maxUsd` filter on this.
    ///
    /// Native/quote-token value.
    #[serde(rename = "amountNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub amount_native: f64,
    /// What the swap was worth. `minUsd` and `maxUsd` filter on this.
    ///
    /// Exact source or precomputed native/quote-token string. Division-derived values are precision-limited.
    #[serde(rename = "amountNativeStr")]
    pub amount_native_str: String,
    /// What the swap was worth. `minUsd` and `maxUsd` filter on this.
    ///
    /// USD value.
    #[serde(rename = "amountUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub amount_usd: f64,
    /// What the swap was worth. `minUsd` and `maxUsd` filter on this.
    ///
    /// Exact string representation of the USD value.
    #[serde(rename = "amountUsdStr")]
    pub amount_usd_str: String,
    /// Chain the swap happened on.
    pub chain: LabeledWalletSwapChain,
    /// Identifier of the swap: `{txHash}:{logPlaceInBlock}`.
    pub id: String,
    /// Labels carried by that wallet. Empty when the wallet has no label and
    /// was included because `unlabeledFomoChains` listed this chain.
    pub labels: Vec<WalletLabelInfo>,
    /// Present when this swap's execution program is the FOMO program.
    /// Absent when the program is something else, or when this row was loaded
    /// from the labeled-wallet query, which does not read `program_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
    /// Whether the wallet bought or sold that token.
    pub side: LabeledWalletSwapSide,
    /// Whether you curated this wallet. Absent when the server cannot know.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
    /// Unix epoch milliseconds.
    pub timestamp: i64,
    /// ISO 8601 timestamp string.
    #[serde(rename = "timestampStr")]
    pub timestamp_str: String,
    /// The token that was bought or sold.
    pub token: LabeledWalletSwapToken,
    /// Transaction that carried the swap.
    #[serde(rename = "txHash")]
    pub tx_hash: String,
    /// The wallet that made the swap.
    #[serde(rename = "walletAddress")]
    pub wallet_address: Address,
}

impl LabeledWalletSwap {
    pub fn builder() -> LabeledWalletSwapBuilder {
        <LabeledWalletSwapBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LabeledWalletSwapBuilder {
    age_seconds: Option<i64>,
    amount_native: Option<f64>,
    amount_native_str: Option<String>,
    amount_usd: Option<f64>,
    amount_usd_str: Option<String>,
    chain: Option<LabeledWalletSwapChain>,
    id: Option<String>,
    labels: Option<Vec<WalletLabelInfo>>,
    program: Option<String>,
    side: Option<LabeledWalletSwapSide>,
    subscribed: Option<bool>,
    timestamp: Option<i64>,
    timestamp_str: Option<String>,
    token: Option<LabeledWalletSwapToken>,
    tx_hash: Option<String>,
    wallet_address: Option<Address>,
}

impl LabeledWalletSwapBuilder {
    pub fn age_seconds(mut self, value: i64) -> Self {
        self.age_seconds = Some(value);
        self
    }

    pub fn amount_native(mut self, value: f64) -> Self {
        self.amount_native = Some(value);
        self
    }

    pub fn amount_native_str(mut self, value: impl Into<String>) -> Self {
        self.amount_native_str = Some(value.into());
        self
    }

    pub fn amount_usd(mut self, value: f64) -> Self {
        self.amount_usd = Some(value);
        self
    }

    pub fn amount_usd_str(mut self, value: impl Into<String>) -> Self {
        self.amount_usd_str = Some(value.into());
        self
    }

    pub fn chain(mut self, value: LabeledWalletSwapChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn labels(mut self, value: Vec<WalletLabelInfo>) -> Self {
        self.labels = Some(value);
        self
    }

    pub fn program(mut self, value: impl Into<String>) -> Self {
        self.program = Some(value.into());
        self
    }

    pub fn side(mut self, value: LabeledWalletSwapSide) -> Self {
        self.side = Some(value);
        self
    }

    pub fn subscribed(mut self, value: bool) -> Self {
        self.subscribed = Some(value);
        self
    }

    pub fn timestamp(mut self, value: i64) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.timestamp_str = Some(value.into());
        self
    }

    pub fn token(mut self, value: LabeledWalletSwapToken) -> Self {
        self.token = Some(value);
        self
    }

    pub fn tx_hash(mut self, value: impl Into<String>) -> Self {
        self.tx_hash = Some(value.into());
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LabeledWalletSwap`].
    /// This method will fail if any of the following fields are not set:
    /// - [`age_seconds`](LabeledWalletSwapBuilder::age_seconds)
    /// - [`amount_native`](LabeledWalletSwapBuilder::amount_native)
    /// - [`amount_native_str`](LabeledWalletSwapBuilder::amount_native_str)
    /// - [`amount_usd`](LabeledWalletSwapBuilder::amount_usd)
    /// - [`amount_usd_str`](LabeledWalletSwapBuilder::amount_usd_str)
    /// - [`chain`](LabeledWalletSwapBuilder::chain)
    /// - [`id`](LabeledWalletSwapBuilder::id)
    /// - [`labels`](LabeledWalletSwapBuilder::labels)
    /// - [`side`](LabeledWalletSwapBuilder::side)
    /// - [`timestamp`](LabeledWalletSwapBuilder::timestamp)
    /// - [`timestamp_str`](LabeledWalletSwapBuilder::timestamp_str)
    /// - [`token`](LabeledWalletSwapBuilder::token)
    /// - [`tx_hash`](LabeledWalletSwapBuilder::tx_hash)
    /// - [`wallet_address`](LabeledWalletSwapBuilder::wallet_address)
    pub fn build(self) -> Result<LabeledWalletSwap, BuildError> {
        Ok(LabeledWalletSwap {
            age_seconds: self
                .age_seconds
                .ok_or_else(|| BuildError::missing_field("age_seconds"))?,
            amount_native: self
                .amount_native
                .ok_or_else(|| BuildError::missing_field("amount_native"))?,
            amount_native_str: self
                .amount_native_str
                .ok_or_else(|| BuildError::missing_field("amount_native_str"))?,
            amount_usd: self
                .amount_usd
                .ok_or_else(|| BuildError::missing_field("amount_usd"))?,
            amount_usd_str: self
                .amount_usd_str
                .ok_or_else(|| BuildError::missing_field("amount_usd_str"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            labels: self
                .labels
                .ok_or_else(|| BuildError::missing_field("labels"))?,
            program: self.program,
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
            subscribed: self.subscribed,
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
            timestamp_str: self
                .timestamp_str
                .ok_or_else(|| BuildError::missing_field("timestamp_str"))?,
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
            tx_hash: self
                .tx_hash
                .ok_or_else(|| BuildError::missing_field("tx_hash"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
