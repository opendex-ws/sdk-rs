pub use crate::prelude::*;

/// Query parameters for token_trades
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenTradesQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<SwapType>,
    #[serde(rename = "minUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_usd: Option<f64>,
    #[serde(rename = "maxUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maker: Option<String>,
    #[serde(rename = "includeOutlier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_outlier: Option<bool>,
}

impl TokenTradesQueryRequest {
    pub fn builder() -> TokenTradesQueryRequestBuilder {
        <TokenTradesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenTradesQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
    r#type: Option<SwapType>,
    min_usd: Option<f64>,
    max_usd: Option<f64>,
    maker: Option<String>,
    include_outlier: Option<bool>,
}

impl TokenTradesQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn r#type(mut self, value: SwapType) -> Self {
        self.r#type = Some(value);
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

    pub fn maker(mut self, value: impl Into<String>) -> Self {
        self.maker = Some(value.into());
        self
    }

    pub fn include_outlier(mut self, value: bool) -> Self {
        self.include_outlier = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenTradesQueryRequest`].
    pub fn build(self) -> Result<TokenTradesQueryRequest, BuildError> {
        Ok(TokenTradesQueryRequest {
            page: self.page,
            limit: self.limit,
            r#type: self.r#type,
            min_usd: self.min_usd,
            max_usd: self.max_usd,
            maker: self.maker,
            include_outlier: self.include_outlier,
        })
    }
}
