pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WatchlistCallResponse {
    #[serde(rename = "cursorTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor_timestamp: Option<i64>,
    #[serde(default)]
    pub data: Vec<WatchlistCall>,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
}

impl WatchlistCallResponse {
    pub fn builder() -> WatchlistCallResponseBuilder {
        <WatchlistCallResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistCallResponseBuilder {
    cursor_timestamp: Option<i64>,
    data: Option<Vec<WatchlistCall>>,
    has_more: Option<bool>,
    photo_id: Option<String>,
}

impl WatchlistCallResponseBuilder {
    pub fn cursor_timestamp(mut self, value: i64) -> Self {
        self.cursor_timestamp = Some(value);
        self
    }

    pub fn data(mut self, value: Vec<WatchlistCall>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    pub fn photo_id(mut self, value: impl Into<String>) -> Self {
        self.photo_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WatchlistCallResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WatchlistCallResponseBuilder::data)
    /// - [`has_more`](WatchlistCallResponseBuilder::has_more)
    pub fn build(self) -> Result<WatchlistCallResponse, BuildError> {
        Ok(WatchlistCallResponse {
            cursor_timestamp: self.cursor_timestamp,
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            has_more: self
                .has_more
                .ok_or_else(|| BuildError::missing_field("has_more"))?,
            photo_id: self.photo_id,
        })
    }
}
