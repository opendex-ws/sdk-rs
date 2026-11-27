pub use crate::prelude::*;

/// Query parameters for twitter_subscriptions
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TwitterSubscriptionsQueryRequest {
    /// Case-insensitive substring of the author's handle or name. Omit it for no filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Cursor from a previous page. Omit it for the first page. Each page holds 20 authors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl TwitterSubscriptionsQueryRequest {
    pub fn builder() -> TwitterSubscriptionsQueryRequestBuilder {
        <TwitterSubscriptionsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterSubscriptionsQueryRequestBuilder {
    query: Option<String>,
    cursor: Option<String>,
}

impl TwitterSubscriptionsQueryRequestBuilder {
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TwitterSubscriptionsQueryRequest`].
    pub fn build(self) -> Result<TwitterSubscriptionsQueryRequest, BuildError> {
        Ok(TwitterSubscriptionsQueryRequest {
            query: self.query,
            cursor: self.cursor,
        })
    }
}

