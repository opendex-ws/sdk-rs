pub use crate::prelude::*;

/// Query parameters for trade_list_token_completed
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradeListTokenCompletedQueryRequest {
    /// Cursor from a previous page. Omit it for the first page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl TradeListTokenCompletedQueryRequest {
    pub fn builder() -> TradeListTokenCompletedQueryRequestBuilder {
        <TradeListTokenCompletedQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeListTokenCompletedQueryRequestBuilder {
    cursor: Option<String>,
}

impl TradeListTokenCompletedQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TradeListTokenCompletedQueryRequest`].
    pub fn build(self) -> Result<TradeListTokenCompletedQueryRequest, BuildError> {
        Ok(TradeListTokenCompletedQueryRequest {
            cursor: self.cursor,
        })
    }
}

