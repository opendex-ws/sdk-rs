pub use crate::prelude::*;

/// Query parameters for polymarket_positions
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PolymarketPositionsQueryRequest {
    /// Default `OPEN`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<PolymarketPositionStatus>,
    /// 1 to 500. Default 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// `pagination.next_cursor` of the previous page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl PolymarketPositionsQueryRequest {
    pub fn builder() -> PolymarketPositionsQueryRequestBuilder {
        <PolymarketPositionsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketPositionsQueryRequestBuilder {
    status: Option<PolymarketPositionStatus>,
    limit: Option<i64>,
    cursor: Option<String>,
}

impl PolymarketPositionsQueryRequestBuilder {
    pub fn status(mut self, value: PolymarketPositionStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PolymarketPositionsQueryRequest`].
    pub fn build(self) -> Result<PolymarketPositionsQueryRequest, BuildError> {
        Ok(PolymarketPositionsQueryRequest {
            status: self.status,
            limit: self.limit,
            cursor: self.cursor,
        })
    }
}

