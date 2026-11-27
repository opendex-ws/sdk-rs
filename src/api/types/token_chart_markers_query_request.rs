pub use crate::prelude::*;

/// Query parameters for token_chart_markers
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenChartMarkersQueryRequest {
    /// Window start, Unix epoch seconds. Defaults to 12 hours before `to`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<i64>,
    /// End of the window, as Unix epoch seconds. Omit it for no upper bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<i64>,
    /// Inclusive floor on marker size in USD. Defaults to 10.
    #[serde(rename = "minUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_usd: Option<f64>,
    /// Inclusive ceiling on marker size in USD. Must not be below `minUsd`.
    #[serde(rename = "maxUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_usd: Option<f64>,
    /// Show only markers from wallets you track. Requires authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curated: Option<bool>,
}

impl TokenChartMarkersQueryRequest {
    pub fn builder() -> TokenChartMarkersQueryRequestBuilder {
        <TokenChartMarkersQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenChartMarkersQueryRequestBuilder {
    from: Option<i64>,
    to: Option<i64>,
    min_usd: Option<f64>,
    max_usd: Option<f64>,
    curated: Option<bool>,
}

impl TokenChartMarkersQueryRequestBuilder {
    pub fn from(mut self, value: i64) -> Self {
        self.from = Some(value);
        self
    }

    pub fn to(mut self, value: i64) -> Self {
        self.to = Some(value);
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

    pub fn curated(mut self, value: bool) -> Self {
        self.curated = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenChartMarkersQueryRequest`].
    pub fn build(self) -> Result<TokenChartMarkersQueryRequest, BuildError> {
        Ok(TokenChartMarkersQueryRequest {
            from: self.from,
            to: self.to,
            min_usd: self.min_usd,
            max_usd: self.max_usd,
            curated: self.curated,
        })
    }
}

