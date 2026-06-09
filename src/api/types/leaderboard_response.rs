pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct LeaderboardResponse {
    #[serde(default)]
    pub data: Vec<LeaderboardEntry>,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub page: i64,
}

impl LeaderboardResponse {
    pub fn builder() -> LeaderboardResponseBuilder {
        <LeaderboardResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LeaderboardResponseBuilder {
    data: Option<Vec<LeaderboardEntry>>,
    has_more: Option<bool>,
    limit: Option<i64>,
    page: Option<i64>,
}

impl LeaderboardResponseBuilder {
    pub fn data(mut self, value: Vec<LeaderboardEntry>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LeaderboardResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](LeaderboardResponseBuilder::data)
    /// - [`has_more`](LeaderboardResponseBuilder::has_more)
    /// - [`limit`](LeaderboardResponseBuilder::limit)
    /// - [`page`](LeaderboardResponseBuilder::page)
    pub fn build(self) -> Result<LeaderboardResponse, BuildError> {
        Ok(LeaderboardResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            has_more: self
                .has_more
                .ok_or_else(|| BuildError::missing_field("has_more"))?,
            limit: self
                .limit
                .ok_or_else(|| BuildError::missing_field("limit"))?,
            page: self.page.ok_or_else(|| BuildError::missing_field("page"))?,
        })
    }
}
