pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MarketplaceQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity: Option<MarketplaceActivity>,
    /// Case-insensitive publisher-name search. At most 255 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator: Option<String>,
    /// Opaque cursor returned by the preceding page. Cursors are scoped to the
    /// complete filter set and can be invalidated when the catalog changes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Maximum stop-out rate as a public percentage, from 0 through 100.
    #[serde(rename = "maxStopOutRatePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_stop_out_rate_pct: Option<f64>,
    /// Maximum win rate as a public percentage, from 0 through 100.
    #[serde(rename = "maxWinRatePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_win_rate_pct: Option<f64>,
    /// Minimum ranking performance score, from 0 through 30.
    #[serde(rename = "minPerformance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_performance: Option<i64>,
    /// Minimum number of distinct users with an active subscription bot.
    #[serde(rename = "minUsers")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_users: Option<i64>,
    /// Minimum win rate as a public percentage, from 0 through 100.
    #[serde(rename = "minWinRatePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_win_rate_pct: Option<f64>,
    /// Exact publisher UUID or username, for public profile grids.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<MarketplaceView>,
}

impl MarketplaceQuery {
    pub fn builder() -> MarketplaceQueryBuilder {
        <MarketplaceQueryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketplaceQueryBuilder {
    activity: Option<MarketplaceActivity>,
    creator: Option<String>,
    cursor: Option<String>,
    max_stop_out_rate_pct: Option<f64>,
    max_win_rate_pct: Option<f64>,
    min_performance: Option<i64>,
    min_users: Option<i64>,
    min_win_rate_pct: Option<f64>,
    publisher: Option<String>,
    view: Option<MarketplaceView>,
}

impl MarketplaceQueryBuilder {
    pub fn activity(mut self, value: MarketplaceActivity) -> Self {
        self.activity = Some(value);
        self
    }

    pub fn creator(mut self, value: impl Into<String>) -> Self {
        self.creator = Some(value.into());
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn max_stop_out_rate_pct(mut self, value: f64) -> Self {
        self.max_stop_out_rate_pct = Some(value);
        self
    }

    pub fn max_win_rate_pct(mut self, value: f64) -> Self {
        self.max_win_rate_pct = Some(value);
        self
    }

    pub fn min_performance(mut self, value: i64) -> Self {
        self.min_performance = Some(value);
        self
    }

    pub fn min_users(mut self, value: i64) -> Self {
        self.min_users = Some(value);
        self
    }

    pub fn min_win_rate_pct(mut self, value: f64) -> Self {
        self.min_win_rate_pct = Some(value);
        self
    }

    pub fn publisher(mut self, value: impl Into<String>) -> Self {
        self.publisher = Some(value.into());
        self
    }

    pub fn view(mut self, value: MarketplaceView) -> Self {
        self.view = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketplaceQuery`].
    pub fn build(self) -> Result<MarketplaceQuery, BuildError> {
        Ok(MarketplaceQuery {
            activity: self.activity,
            creator: self.creator,
            cursor: self.cursor,
            max_stop_out_rate_pct: self.max_stop_out_rate_pct,
            max_win_rate_pct: self.max_win_rate_pct,
            min_performance: self.min_performance,
            min_users: self.min_users,
            min_win_rate_pct: self.min_win_rate_pct,
            publisher: self.publisher,
            view: self.view,
        })
    }
}
