pub use crate::prelude::*;

/// A tweet naming the token, rendered as a chart marker.
/// Unlike a thesis the author is an X account with no wallet, so identity comes
/// from `"ScraperAuthor"` rather than `"WalletLabel"`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ChartMarkerTweet {
    /// Age in seconds at serialization time.
    #[serde(rename = "ageSeconds")]
    pub age_seconds: i64,
    /// Follower count at the time the scraper last saw the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub followers: Option<i64>,
    /// The author's X handle, without the `@`.
    pub handle: String,
    /// The scraper's id for the tweet.
    pub id: String,
    /// Display name, when the account sets one apart from the handle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Avatar to show alongside the tweet.
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
    /// The tweet text.
    pub text: String,
    /// Unix epoch milliseconds.
    pub timestamp: i64,
    /// ISO 8601 timestamp string.
    #[serde(rename = "timestampStr")]
    pub timestamp_str: String,
    /// Permalink to the tweet.
    pub url: String,
}

impl ChartMarkerTweet {
    pub fn builder() -> ChartMarkerTweetBuilder {
        <ChartMarkerTweetBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChartMarkerTweetBuilder {
    age_seconds: Option<i64>,
    followers: Option<i64>,
    handle: Option<String>,
    id: Option<String>,
    name: Option<String>,
    photo_id: Option<String>,
    text: Option<String>,
    timestamp: Option<i64>,
    timestamp_str: Option<String>,
    url: Option<String>,
}

impl ChartMarkerTweetBuilder {
    pub fn age_seconds(mut self, value: i64) -> Self {
        self.age_seconds = Some(value);
        self
    }

    pub fn followers(mut self, value: i64) -> Self {
        self.followers = Some(value);
        self
    }

    pub fn handle(mut self, value: impl Into<String>) -> Self {
        self.handle = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn photo_id(mut self, value: impl Into<String>) -> Self {
        self.photo_id = Some(value.into());
        self
    }

    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    pub fn timestamp(mut self, value: i64) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.timestamp_str = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ChartMarkerTweet`].
    /// This method will fail if any of the following fields are not set:
    /// - [`age_seconds`](ChartMarkerTweetBuilder::age_seconds)
    /// - [`handle`](ChartMarkerTweetBuilder::handle)
    /// - [`id`](ChartMarkerTweetBuilder::id)
    /// - [`text`](ChartMarkerTweetBuilder::text)
    /// - [`timestamp`](ChartMarkerTweetBuilder::timestamp)
    /// - [`timestamp_str`](ChartMarkerTweetBuilder::timestamp_str)
    /// - [`url`](ChartMarkerTweetBuilder::url)
    pub fn build(self) -> Result<ChartMarkerTweet, BuildError> {
        Ok(ChartMarkerTweet {
            age_seconds: self
                .age_seconds
                .ok_or_else(|| BuildError::missing_field("age_seconds"))?,
            followers: self.followers,
            handle: self
                .handle
                .ok_or_else(|| BuildError::missing_field("handle"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name,
            photo_id: self.photo_id,
            text: self.text.ok_or_else(|| BuildError::missing_field("text"))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
            timestamp_str: self
                .timestamp_str
                .ok_or_else(|| BuildError::missing_field("timestamp_str"))?,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
        })
    }
}
