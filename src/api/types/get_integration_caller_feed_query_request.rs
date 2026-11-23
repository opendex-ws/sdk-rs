pub use crate::prelude::*;

/// Query parameters for get_integration_caller_feed
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetIntegrationCallerFeedQueryRequest {
    /// Minimum current token price in USD, as a decimal query string.
    #[serde(rename = "minPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_price: Option<String>,
    /// Maximum current token price in USD, as a decimal query string.
    #[serde(rename = "maxPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_price: Option<String>,
    /// Minimum since-call all-time-high market-cap multiplier, as a decimal query string.
    #[serde(rename = "minMultiplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_multiplier: Option<String>,
    /// Maximum since-call all-time-high market-cap multiplier, as a decimal query string.
    #[serde(rename = "maxMultiplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_multiplier: Option<String>,
    /// Minimum current token market capitalization in USD, as a decimal query string.
    #[serde(rename = "minMarketcap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_marketcap: Option<String>,
    /// Maximum current token market capitalization in USD, as a decimal query string.
    #[serde(rename = "maxMarketcap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_marketcap: Option<String>,
    /// Chains to include. Accepts bracketed, repeated, and CSV `chains` values.
    pub chains: Vec<Option<Chain>>,
    /// Opaque cursor from this feed with the same filters. Omit for the first page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// JSON-text predicate array for this integration's historical filterable fields. All predicates must match. URL-encode once; numbers and booleans remain JSON values. Example: [{"field":"followers","op":"gte","value":1500},{"field":"tags","op":"containsAll","value":["research","momentum"]}]. Omit or use [] for no metadata filter. At most 32 predicates and 8192 bytes.
    #[serde(rename = "metaFilter")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta_filter: Option<String>,
}

impl GetIntegrationCallerFeedQueryRequest {
    pub fn builder() -> GetIntegrationCallerFeedQueryRequestBuilder {
        <GetIntegrationCallerFeedQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetIntegrationCallerFeedQueryRequestBuilder {
    min_price: Option<String>,
    max_price: Option<String>,
    min_multiplier: Option<String>,
    max_multiplier: Option<String>,
    min_marketcap: Option<String>,
    max_marketcap: Option<String>,
    chains: Option<Vec<Option<Chain>>>,
    cursor: Option<String>,
    meta_filter: Option<String>,
}

impl GetIntegrationCallerFeedQueryRequestBuilder {
    pub fn min_price(mut self, value: impl Into<String>) -> Self {
        self.min_price = Some(value.into());
        self
    }

    pub fn max_price(mut self, value: impl Into<String>) -> Self {
        self.max_price = Some(value.into());
        self
    }

    pub fn min_multiplier(mut self, value: impl Into<String>) -> Self {
        self.min_multiplier = Some(value.into());
        self
    }

    pub fn max_multiplier(mut self, value: impl Into<String>) -> Self {
        self.max_multiplier = Some(value.into());
        self
    }

    pub fn min_marketcap(mut self, value: impl Into<String>) -> Self {
        self.min_marketcap = Some(value.into());
        self
    }

    pub fn max_marketcap(mut self, value: impl Into<String>) -> Self {
        self.max_marketcap = Some(value.into());
        self
    }

    pub fn chains(mut self, value: Vec<Option<Chain>>) -> Self {
        self.chains = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn meta_filter(mut self, value: impl Into<String>) -> Self {
        self.meta_filter = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetIntegrationCallerFeedQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chains`](GetIntegrationCallerFeedQueryRequestBuilder::chains)
    pub fn build(self) -> Result<GetIntegrationCallerFeedQueryRequest, BuildError> {
        Ok(GetIntegrationCallerFeedQueryRequest {
            min_price: self.min_price,
            max_price: self.max_price,
            min_multiplier: self.min_multiplier,
            max_multiplier: self.max_multiplier,
            min_marketcap: self.min_marketcap,
            max_marketcap: self.max_marketcap,
            chains: self
                .chains
                .ok_or_else(|| BuildError::missing_field("chains"))?,
            cursor: self.cursor,
            meta_filter: self.meta_filter,
        })
    }
}
