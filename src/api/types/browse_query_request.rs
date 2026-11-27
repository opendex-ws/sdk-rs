pub use crate::prelude::*;

/// Query parameters for browse
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BrowseQueryRequest {
    /// Catalog view. Defaults to PUBLIC.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<BrowseRequestView>,
    /// Opaque cursor from the preceding page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Case-insensitive creator search, at most 255 bytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator: Option<String>,
    /// Exact publisher UUID or username.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    /// Minimum ranking performance score from 0 through 30.
    #[serde(rename = "minPerformance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_performance: Option<i64>,
    /// Minimum win rate percentage from 0 through 100.
    #[serde(rename = "minWinRatePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_win_rate_pct: Option<f64>,
    /// Maximum win rate percentage from 0 through 100.
    #[serde(rename = "maxWinRatePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_win_rate_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity: Option<MarketplaceActivity>,
    /// Minimum distinct users with active subscription bots.
    #[serde(rename = "minUsers")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_users: Option<i64>,
    /// Maximum stop-out percentage from 0 through 100.
    #[serde(rename = "maxStopOutRatePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_stop_out_rate_pct: Option<f64>,
}

impl BrowseQueryRequest {
    pub fn builder() -> BrowseQueryRequestBuilder {
        <BrowseQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BrowseQueryRequestBuilder {
    view: Option<BrowseRequestView>,
    cursor: Option<String>,
    creator: Option<String>,
    publisher: Option<String>,
    min_performance: Option<i64>,
    min_win_rate_pct: Option<f64>,
    max_win_rate_pct: Option<f64>,
    activity: Option<MarketplaceActivity>,
    min_users: Option<i64>,
    max_stop_out_rate_pct: Option<f64>,
}

impl BrowseQueryRequestBuilder {
    pub fn view(mut self, value: BrowseRequestView) -> Self {
        self.view = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn creator(mut self, value: impl Into<String>) -> Self {
        self.creator = Some(value.into());
        self
    }

    pub fn publisher(mut self, value: impl Into<String>) -> Self {
        self.publisher = Some(value.into());
        self
    }

    pub fn min_performance(mut self, value: i64) -> Self {
        self.min_performance = Some(value);
        self
    }

    pub fn min_win_rate_pct(mut self, value: f64) -> Self {
        self.min_win_rate_pct = Some(value);
        self
    }

    pub fn max_win_rate_pct(mut self, value: f64) -> Self {
        self.max_win_rate_pct = Some(value);
        self
    }

    pub fn activity(mut self, value: MarketplaceActivity) -> Self {
        self.activity = Some(value);
        self
    }

    pub fn min_users(mut self, value: i64) -> Self {
        self.min_users = Some(value);
        self
    }

    pub fn max_stop_out_rate_pct(mut self, value: f64) -> Self {
        self.max_stop_out_rate_pct = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BrowseQueryRequest`].
    pub fn build(self) -> Result<BrowseQueryRequest, BuildError> {
        Ok(BrowseQueryRequest {
            view: self.view,
            cursor: self.cursor,
            creator: self.creator,
            publisher: self.publisher,
            min_performance: self.min_performance,
            min_win_rate_pct: self.min_win_rate_pct,
            max_win_rate_pct: self.max_win_rate_pct,
            activity: self.activity,
            min_users: self.min_users,
            max_stop_out_rate_pct: self.max_stop_out_rate_pct,
        })
    }
}

