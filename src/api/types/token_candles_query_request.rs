pub use crate::prelude::*;

/// Query parameters for token_candles
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TokenCandlesQueryRequest {
    pub frame: CandleFrame,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marketcap: Option<bool>,
}

impl TokenCandlesQueryRequest {
    pub fn builder() -> TokenCandlesQueryRequestBuilder {
        <TokenCandlesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenCandlesQueryRequestBuilder {
    frame: Option<CandleFrame>,
    to: Option<i64>,
    count: Option<i64>,
    marketcap: Option<bool>,
}

impl TokenCandlesQueryRequestBuilder {
    pub fn frame(mut self, value: CandleFrame) -> Self {
        self.frame = Some(value);
        self
    }

    pub fn to(mut self, value: i64) -> Self {
        self.to = Some(value);
        self
    }

    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn marketcap(mut self, value: bool) -> Self {
        self.marketcap = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenCandlesQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`frame`](TokenCandlesQueryRequestBuilder::frame)
    pub fn build(self) -> Result<TokenCandlesQueryRequest, BuildError> {
        Ok(TokenCandlesQueryRequest {
            frame: self
                .frame
                .ok_or_else(|| BuildError::missing_field("frame"))?,
            to: self.to,
            count: self.count,
            marketcap: self.marketcap,
        })
    }
}
