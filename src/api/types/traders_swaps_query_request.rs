pub use crate::prelude::*;

/// Query parameters for traders_swaps
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradersSwapsQueryRequest {
    /// Cursor from a previous page. Omit it for the first page. Each page holds 20 swaps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl TradersSwapsQueryRequest {
    pub fn builder() -> TradersSwapsQueryRequestBuilder {
        <TradersSwapsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradersSwapsQueryRequestBuilder {
    cursor: Option<String>,
}

impl TradersSwapsQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TradersSwapsQueryRequest`].
    pub fn build(self) -> Result<TradersSwapsQueryRequest, BuildError> {
        Ok(TradersSwapsQueryRequest {
            cursor: self.cursor,
        })
    }
}

