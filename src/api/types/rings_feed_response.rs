pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct RingsFeedResponse {
    #[serde(rename = "nextCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    pub rows: Vec<RingFeedRow>,
}

impl RingsFeedResponse {
    pub fn builder() -> RingsFeedResponseBuilder {
        <RingsFeedResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsFeedResponseBuilder {
    next_cursor: Option<String>,
    rows: Option<Vec<RingFeedRow>>,
}

impl RingsFeedResponseBuilder {
    pub fn next_cursor(mut self, value: impl Into<String>) -> Self {
        self.next_cursor = Some(value.into());
        self
    }

    pub fn rows(mut self, value: Vec<RingFeedRow>) -> Self {
        self.rows = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsFeedResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rows`](RingsFeedResponseBuilder::rows)
    pub fn build(self) -> Result<RingsFeedResponse, BuildError> {
        Ok(RingsFeedResponse {
            next_cursor: self.next_cursor,
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
        })
    }
}
