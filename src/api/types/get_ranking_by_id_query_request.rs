pub use crate::prelude::*;

/// Query parameters for get_ranking_by_id
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetRankingByIdQueryRequest {
    /// Window the ranking statistics are measured over. Defaults to `30d`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeframe: Option<WatchlistRankingTimeframe>,
}

impl GetRankingByIdQueryRequest {
    pub fn builder() -> GetRankingByIdQueryRequestBuilder {
        <GetRankingByIdQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetRankingByIdQueryRequestBuilder {
    timeframe: Option<WatchlistRankingTimeframe>,
}

impl GetRankingByIdQueryRequestBuilder {
    pub fn timeframe(mut self, value: WatchlistRankingTimeframe) -> Self {
        self.timeframe = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetRankingByIdQueryRequest`].
    pub fn build(self) -> Result<GetRankingByIdQueryRequest, BuildError> {
        Ok(GetRankingByIdQueryRequest {
            timeframe: self.timeframe,
        })
    }
}

