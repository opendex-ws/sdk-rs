pub use crate::prelude::*;

/// A media attachment associated with a Twitter event or referenced tweet, including its media kind and URL when available.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TwitterMediaItem {
    /// Kind of media: `IMAGE`, `VIDEO`, or `THUMBNAIL`. Unknown upstream values pass through as strings.
    pub r#type: TwitterMediaType,
    /// URL of the media, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl TwitterMediaItem {
    pub fn builder() -> TwitterMediaItemBuilder {
        <TwitterMediaItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterMediaItemBuilder {
    r#type: Option<TwitterMediaType>,
    url: Option<String>,
}

impl TwitterMediaItemBuilder {
    pub fn r#type(mut self, value: TwitterMediaType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TwitterMediaItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](TwitterMediaItemBuilder::r#type)
    pub fn build(self) -> Result<TwitterMediaItem, BuildError> {
        Ok(TwitterMediaItem {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            url: self.url,
        })
    }
}
