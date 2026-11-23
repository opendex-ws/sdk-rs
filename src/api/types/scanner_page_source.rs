pub use crate::prelude::*;

/// Configuration for one scanner tab, including pagination, ranking, sort direction, activity timeframe, and token filters.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ScannerPageSource {
    /// Page to fetch. Omit it for the first page. A cursor only works with the tab and settings it was issued for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Sort direction, `asc` or `desc`. Omit it for the tab default, which is `desc`.
    #[serde(rename = "orderBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<OrderBy>,
    /// Metric to rank by. Omit it for the tab default: `age` for `new`, `trending` for `trending`, `volume` for `topVolume`, `price24H` for `topGainers`.
    #[serde(rename = "rankBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank_by: Option<RankBy>,
    /// Window for the time-based metrics. Omit it for the tab default, which is `24H` on every tab.
    #[serde(rename = "timeFrame")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_frame: Option<TimeFrame>,
    /// Extra filters for this tab. Omit it for none. A cursor only works with the filters it was issued for.
    #[serde(rename = "tokenFilter")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_filter: Option<TokenFilter>,
}

impl ScannerPageSource {
    pub fn builder() -> ScannerPageSourceBuilder {
        <ScannerPageSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerPageSourceBuilder {
    cursor: Option<String>,
    order_by: Option<OrderBy>,
    rank_by: Option<RankBy>,
    time_frame: Option<TimeFrame>,
    token_filter: Option<TokenFilter>,
}

impl ScannerPageSourceBuilder {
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

    /// Consumes the builder and constructs a [`ScannerPageSource`].
    pub fn build(self) -> Result<ScannerPageSource, BuildError> {
        Ok(ScannerPageSource {
            cursor: self.cursor,
            order_by: self.order_by,
            rank_by: self.rank_by,
            time_frame: self.time_frame,
            token_filter: self.token_filter,
        })
    }
}
