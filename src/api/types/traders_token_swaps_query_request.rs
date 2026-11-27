pub use crate::prelude::*;

/// Query parameters for traders_token_swaps
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradersTokenSwapsQueryRequest {
    /// Cursor from a previous page. Omit it for the first page. Each page holds 20 swaps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl TradersTokenSwapsQueryRequest {
    pub fn builder() -> TradersTokenSwapsQueryRequestBuilder {
        <TradersTokenSwapsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradersTokenSwapsQueryRequestBuilder {
    cursor: Option<String>,
}

impl TradersTokenSwapsQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TradersTokenSwapsQueryRequest`].
    pub fn build(self) -> Result<TradersTokenSwapsQueryRequest, BuildError> {
        Ok(TradersTokenSwapsQueryRequest {
            cursor: self.cursor,
        })
    }
}

