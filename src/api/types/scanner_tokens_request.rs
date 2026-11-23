pub use crate::prelude::*;

/// Optional controls for selecting, ranking, filtering, sorting, and paginating scanner token results.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ScannerTokensRequest {
    /// Cursor from an earlier response. Omit it for the first page; reuse it with the same route and filters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Sort direction for the ranking. Defaults to `desc`, and the trenches routes always use `desc`.
    #[serde(rename = "orderBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<OrderBy>,
    /// Attribute to rank results by. Defaults to the view's ranking, or `trending` without a view. The `price*` rankings use their own named window and ignore `timeFrame`.
    #[serde(rename = "rankBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank_by: Option<RankBy>,
    /// Window the scanner metrics cover. Defaults to `24H`. A route that names a timeframe in its path overrides it.
    #[serde(rename = "timeFrame")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_frame: Option<TimeFrame>,
    /// Criteria the tokens must meet. Omit it to filter nothing.
    #[serde(rename = "tokenFilter")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_filter: Option<TokenFilter>,
    /// Page preset that picks a ranking, order, and timeframe. Defaults to `trending`. Set `rankBy`, `orderBy`, or `timeFrame` to override part of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<ScannerView>,
}

impl ScannerTokensRequest {
    pub fn builder() -> ScannerTokensRequestBuilder {
        <ScannerTokensRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerTokensRequestBuilder {
    cursor: Option<String>,
    order_by: Option<OrderBy>,
    rank_by: Option<RankBy>,
    time_frame: Option<TimeFrame>,
    token_filter: Option<TokenFilter>,
    view: Option<ScannerView>,
}

impl ScannerTokensRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn order_by(mut self, value: OrderBy) -> Self {
        self.order_by = Some(value);
        self
    }

    pub fn rank_by(mut self, value: RankBy) -> Self {
        self.rank_by = Some(value);
        self
    }

    pub fn time_frame(mut self, value: TimeFrame) -> Self {
        self.time_frame = Some(value);
        self
    }

    pub fn token_filter(mut self, value: TokenFilter) -> Self {
        self.token_filter = Some(value);
        self
    }

    pub fn view(mut self, value: ScannerView) -> Self {
        self.view = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerTokensRequest`].
    pub fn build(self) -> Result<ScannerTokensRequest, BuildError> {
        Ok(ScannerTokensRequest {
            cursor: self.cursor,
            order_by: self.order_by,
            rank_by: self.rank_by,
            time_frame: self.time_frame,
            token_filter: self.token_filter,
            view: self.view,
        })
    }
}
