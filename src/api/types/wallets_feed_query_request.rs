pub use crate::prelude::*;

/// Query parameters for wallets_feed
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WalletsFeedQueryRequest {
    /// Labels to include. Accepts `labels[]=name`, repeated `labels=name`, and CSV `labels=name,other`.
    pub labels: Vec<Option<String>>,
    /// Platforms to include. Accepts `sources[]=FOMO`, repeated `sources=FOMO`, and CSV `sources=FOMO,KOL`.
    pub sources: Vec<Option<String>>,
    /// Restrict to these wallets. Accepts `wallets[]=address`, repeated `wallets=address`, and CSV `wallets=address,other`.
    pub wallets: Vec<Option<String>>,
    /// Only swaps from wallets you curated. Requires authentication.
    ///
    /// REST only. The socket has no `curated` param: subscribe to
    /// `wallets:personal` instead, which is the curated stream.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curated: Option<bool>,
    /// Chain to read. Defaults to `SOL`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// Chains whose FOMO-program swaps are included even when the wallet has
    /// no label. Accepts `unlabeledFomoChains[]=RH`, a repeated param, and CSV.
    /// Omit for the labeled feed only.
    #[serde(rename = "unlabeledFomoChains")]
    pub unlabeled_fomo_chains: Vec<Option<String>>,
    /// How far back to look, in minutes. Defaults to 10, which is also the cap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minutes: Option<i64>,
    /// Inclusive floor on swap size in USD. Defaults to 10.
    #[serde(rename = "minUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_usd: Option<f64>,
    /// Inclusive ceiling on swap size in USD. Must not be below `minUsd`.
    #[serde(rename = "maxUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_usd: Option<f64>,
    /// `BUY` or `SELL`. Omit for both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub side: Option<String>,
    /// Maximum rows to return. Capped at 500.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl WalletsFeedQueryRequest {
    pub fn builder() -> WalletsFeedQueryRequestBuilder {
        <WalletsFeedQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletsFeedQueryRequestBuilder {
    labels: Option<Vec<Option<String>>>,
    sources: Option<Vec<Option<String>>>,
    wallets: Option<Vec<Option<String>>>,
    curated: Option<bool>,
    chain: Option<Chain>,
    unlabeled_fomo_chains: Option<Vec<Option<String>>>,
    minutes: Option<i64>,
    min_usd: Option<f64>,
    max_usd: Option<f64>,
    side: Option<String>,
    limit: Option<i64>,
}

impl WalletsFeedQueryRequestBuilder {
    pub fn labels(mut self, value: Vec<Option<String>>) -> Self {
        self.labels = Some(value);
        self
    }

    pub fn sources(mut self, value: Vec<Option<String>>) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn wallets(mut self, value: Vec<Option<String>>) -> Self {
        self.wallets = Some(value);
        self
    }

    pub fn curated(mut self, value: bool) -> Self {
        self.curated = Some(value);
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn unlabeled_fomo_chains(mut self, value: Vec<Option<String>>) -> Self {
        self.unlabeled_fomo_chains = Some(value);
        self
    }

    pub fn minutes(mut self, value: i64) -> Self {
        self.minutes = Some(value);
        self
    }

    pub fn min_usd(mut self, value: f64) -> Self {
        self.min_usd = Some(value);
        self
    }

    pub fn max_usd(mut self, value: f64) -> Self {
        self.max_usd = Some(value);
        self
    }

    pub fn side(mut self, value: impl Into<String>) -> Self {
        self.side = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletsFeedQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`labels`](WalletsFeedQueryRequestBuilder::labels)
    /// - [`sources`](WalletsFeedQueryRequestBuilder::sources)
    /// - [`wallets`](WalletsFeedQueryRequestBuilder::wallets)
    /// - [`unlabeled_fomo_chains`](WalletsFeedQueryRequestBuilder::unlabeled_fomo_chains)
    pub fn build(self) -> Result<WalletsFeedQueryRequest, BuildError> {
        Ok(WalletsFeedQueryRequest {
            labels: self
                .labels
                .ok_or_else(|| BuildError::missing_field("labels"))?,
            sources: self
                .sources
                .ok_or_else(|| BuildError::missing_field("sources"))?,
            wallets: self
                .wallets
                .ok_or_else(|| BuildError::missing_field("wallets"))?,
            curated: self.curated,
            chain: self.chain,
            unlabeled_fomo_chains: self
                .unlabeled_fomo_chains
                .ok_or_else(|| BuildError::missing_field("unlabeled_fomo_chains"))?,
            minutes: self.minutes,
            min_usd: self.min_usd,
            max_usd: self.max_usd,
            side: self.side,
            limit: self.limit,
        })
    }
}
