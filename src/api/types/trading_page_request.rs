pub use crate::prelude::*;

/// Optional request parameters for the authenticated trading-page composite. Use `sources` to control pagination for the active- and completed-trades lists; all five sections are attempted on every request.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradingPageRequest {
    /// Settings for the trading-page sections. Every section still loads when you omit its entry. A non-`null` trade-list `cursor` is currently rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<TradingPageSources>,
}

impl TradingPageRequest {
    pub fn builder() -> TradingPageRequestBuilder {
        <TradingPageRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradingPageRequestBuilder {
    sources: Option<TradingPageSources>,
}

impl TradingPageRequestBuilder {
    pub fn sources(mut self, value: TradingPageSources) -> Self {
        self.sources = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradingPageRequest`].
    pub fn build(self) -> Result<TradingPageRequest, BuildError> {
        Ok(TradingPageRequest {
            sources: self.sources,
        })
    }
}
