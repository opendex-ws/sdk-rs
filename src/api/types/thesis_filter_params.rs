pub use crate::prelude::*;

/// Subscribe params for the `wallets:thesis` and `wallets:thesis:personal`
/// topics.
/// 
/// Every field is optional and narrows the stream.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ThesisFilterParams {
    /// Chains to include. Omit for every chain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chains: Option<Vec<String>>,
    /// Labels to include, case-insensitive. Omit for every label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<String>>,
    /// Inclusive floor on market cap in USD at post time.
    #[serde(rename = "minMarketcapUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_marketcap_usd: Option<f64>,
    /// Sources to include (`FOMO`, `PUMPFUN`). Omit for every source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<Vec<String>>,
    /// Only theses about this token. Omit for every token.
    #[serde(rename = "tokenAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_address: Option<String>,
}

impl ThesisFilterParams {
    pub fn builder() -> ThesisFilterParamsBuilder {
        <ThesisFilterParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ThesisFilterParamsBuilder {
    chains: Option<Vec<String>>,
    labels: Option<Vec<String>>,
    min_marketcap_usd: Option<f64>,
    sources: Option<Vec<String>>,
    token_address: Option<String>,
}

impl ThesisFilterParamsBuilder {
    pub fn chains(mut self, value: Vec<String>) -> Self {
        self.chains = Some(value);
        self
    }

    pub fn labels(mut self, value: Vec<String>) -> Self {
        self.labels = Some(value);
        self
    }

    pub fn min_marketcap_usd(mut self, value: f64) -> Self {
        self.min_marketcap_usd = Some(value);
        self
    }

    pub fn sources(mut self, value: Vec<String>) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ThesisFilterParams`].
    pub fn build(self) -> Result<ThesisFilterParams, BuildError> {
        Ok(ThesisFilterParams {
            chains: self.chains,
            labels: self.labels,
            min_marketcap_usd: self.min_marketcap_usd,
            sources: self.sources,
            token_address: self.token_address,
        })
    }
}
