pub use crate::prelude::*;

/// Subscribe params for the `wallets:feed` and `wallets:personal` topics.
/// 
/// Every field is optional and narrows the stream.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LabeledWalletFilterParams {
    /// Chains to include. Omit for every chain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chains: Option<Vec<String>>,
    /// Labels to include, case-insensitive. Omit for every label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<String>>,
    /// Inclusive ceiling on swap size in USD. Must not be below `minUsd`.
    #[serde(rename = "maxUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_usd: Option<i64>,
    /// Inclusive floor on swap size in USD. Defaults to 10.
    #[serde(rename = "minUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_usd: Option<i64>,
    /// `BUY` or `SELL`. Omit for both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub side: Option<String>,
    /// Platforms to include. Omit for every platform.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<Vec<String>>,
    /// Chains whose FOMO-program swaps are included even when the wallet has
    /// no label. Omit, or send an empty list, for the labeled feed only.
    #[serde(rename = "unlabeledFomoChains")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unlabeled_fomo_chains: Option<Vec<String>>,
    /// Restrict to these wallet addresses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<Vec<String>>,
}

impl LabeledWalletFilterParams {
    pub fn builder() -> LabeledWalletFilterParamsBuilder {
        <LabeledWalletFilterParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LabeledWalletFilterParamsBuilder {
    chains: Option<Vec<String>>,
    labels: Option<Vec<String>>,
    max_usd: Option<i64>,
    min_usd: Option<i64>,
    side: Option<String>,
    sources: Option<Vec<String>>,
    unlabeled_fomo_chains: Option<Vec<String>>,
    wallets: Option<Vec<String>>,
}

impl LabeledWalletFilterParamsBuilder {
    pub fn chains(mut self, value: Vec<String>) -> Self {
        self.chains = Some(value);
        self
    }

    pub fn labels(mut self, value: Vec<String>) -> Self {
        self.labels = Some(value);
        self
    }

    pub fn max_usd(mut self, value: i64) -> Self {
        self.max_usd = Some(value);
        self
    }

    pub fn min_usd(mut self, value: i64) -> Self {
        self.min_usd = Some(value);
        self
    }

    pub fn side(mut self, value: impl Into<String>) -> Self {
        self.side = Some(value.into());
        self
    }

    pub fn sources(mut self, value: Vec<String>) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn unlabeled_fomo_chains(mut self, value: Vec<String>) -> Self {
        self.unlabeled_fomo_chains = Some(value);
        self
    }

    pub fn wallets(mut self, value: Vec<String>) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LabeledWalletFilterParams`].
    pub fn build(self) -> Result<LabeledWalletFilterParams, BuildError> {
        Ok(LabeledWalletFilterParams {
            chains: self.chains,
            labels: self.labels,
            max_usd: self.max_usd,
            min_usd: self.min_usd,
            side: self.side,
            sources: self.sources,
            unlabeled_fomo_chains: self.unlabeled_fomo_chains,
            wallets: self.wallets,
        })
    }
}
