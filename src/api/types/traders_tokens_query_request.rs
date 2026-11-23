pub use crate::prelude::*;

/// Query parameters for traders_tokens
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradersTokensQueryRequest {
    /// Window the PnL is measured over, aligned to the hour and including the current partial hour.
    #[serde(rename = "timeRange")]
    pub time_range: TokenTimeRange,
    /// Cursor from a previous page. Omit it for the first page. Each page holds 20 tokens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Only return positions with this status, where `ACTIVE` means at least 1% of the bought amount is left. Omit it to include both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<TraderTokenPositionStatus>,
}

impl TradersTokensQueryRequest {
    pub fn builder() -> TradersTokensQueryRequestBuilder {
        <TradersTokensQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradersTokensQueryRequestBuilder {
    time_range: Option<TokenTimeRange>,
    cursor: Option<String>,
    status: Option<TraderTokenPositionStatus>,
}

impl TradersTokensQueryRequestBuilder {
    pub fn time_range(mut self, value: TokenTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn status(mut self, value: TraderTokenPositionStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradersTokensQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`time_range`](TradersTokensQueryRequestBuilder::time_range)
    pub fn build(self) -> Result<TradersTokensQueryRequest, BuildError> {
        Ok(TradersTokensQueryRequest {
            time_range: self
                .time_range
                .ok_or_else(|| BuildError::missing_field("time_range"))?,
            cursor: self.cursor,
            status: self.status,
        })
    }
}
