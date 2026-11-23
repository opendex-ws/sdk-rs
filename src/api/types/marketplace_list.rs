pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MarketplaceList {
    /// Unix epoch milliseconds.
    #[serde(rename = "createdAtTimestamp")]
    pub created_at_timestamp: i64,
    /// ISO 8601 timestamp string.
    #[serde(rename = "createdAtTimestampStr")]
    pub created_at_timestamp_str: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(rename = "listId")]
    pub list_id: String,
    #[serde(rename = "listingId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listing_id: Option<String>,
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
    pub published: bool,
    /// Unix epoch milliseconds.
    #[serde(rename = "publishedAtTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at_timestamp: Option<i64>,
    /// ISO 8601 timestamp string.
    #[serde(rename = "publishedAtTimestampStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at_timestamp_str: Option<String>,
    pub publisher: MarketplacePublisher,
    pub stats: MarketplaceStats,
    pub title: String,
    pub viewer: MarketplaceViewer,
}

impl MarketplaceList {
    pub fn builder() -> MarketplaceListBuilder {
        <MarketplaceListBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketplaceListBuilder {
    created_at_timestamp: Option<i64>,
    created_at_timestamp_str: Option<String>,
    description: Option<String>,
    list_id: Option<String>,
    listing_id: Option<String>,
    photo_id: Option<String>,
    published: Option<bool>,
    published_at_timestamp: Option<i64>,
    published_at_timestamp_str: Option<String>,
    publisher: Option<MarketplacePublisher>,
    stats: Option<MarketplaceStats>,
    title: Option<String>,
    viewer: Option<MarketplaceViewer>,
}

impl MarketplaceListBuilder {
    pub fn created_at_timestamp(mut self, value: i64) -> Self {
        self.created_at_timestamp = Some(value);
        self
    }

    pub fn created_at_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.created_at_timestamp_str = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn list_id(mut self, value: impl Into<String>) -> Self {
        self.list_id = Some(value.into());
        self
    }

    pub fn listing_id(mut self, value: impl Into<String>) -> Self {
        self.listing_id = Some(value.into());
        self
    }

    pub fn photo_id(mut self, value: impl Into<String>) -> Self {
        self.photo_id = Some(value.into());
        self
    }

    pub fn published(mut self, value: bool) -> Self {
        self.published = Some(value);
        self
    }

    pub fn published_at_timestamp(mut self, value: i64) -> Self {
        self.published_at_timestamp = Some(value);
        self
    }

    pub fn published_at_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.published_at_timestamp_str = Some(value.into());
        self
    }

    pub fn publisher(mut self, value: MarketplacePublisher) -> Self {
        self.publisher = Some(value);
        self
    }

    pub fn stats(mut self, value: MarketplaceStats) -> Self {
        self.stats = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn viewer(mut self, value: MarketplaceViewer) -> Self {
        self.viewer = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketplaceList`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created_at_timestamp`](MarketplaceListBuilder::created_at_timestamp)
    /// - [`created_at_timestamp_str`](MarketplaceListBuilder::created_at_timestamp_str)
    /// - [`list_id`](MarketplaceListBuilder::list_id)
    /// - [`published`](MarketplaceListBuilder::published)
    /// - [`publisher`](MarketplaceListBuilder::publisher)
    /// - [`stats`](MarketplaceListBuilder::stats)
    /// - [`title`](MarketplaceListBuilder::title)
    /// - [`viewer`](MarketplaceListBuilder::viewer)
    pub fn build(self) -> Result<MarketplaceList, BuildError> {
        Ok(MarketplaceList {
            created_at_timestamp: self
                .created_at_timestamp
                .ok_or_else(|| BuildError::missing_field("created_at_timestamp"))?,
            created_at_timestamp_str: self
                .created_at_timestamp_str
                .ok_or_else(|| BuildError::missing_field("created_at_timestamp_str"))?,
            description: self.description,
            list_id: self
                .list_id
                .ok_or_else(|| BuildError::missing_field("list_id"))?,
            listing_id: self.listing_id,
            photo_id: self.photo_id,
            published: self
                .published
                .ok_or_else(|| BuildError::missing_field("published"))?,
            published_at_timestamp: self.published_at_timestamp,
            published_at_timestamp_str: self.published_at_timestamp_str,
            publisher: self
                .publisher
                .ok_or_else(|| BuildError::missing_field("publisher"))?,
            stats: self
                .stats
                .ok_or_else(|| BuildError::missing_field("stats"))?,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
            viewer: self
                .viewer
                .ok_or_else(|| BuildError::missing_field("viewer"))?,
        })
    }
}
