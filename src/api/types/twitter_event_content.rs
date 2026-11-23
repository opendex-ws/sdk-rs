pub use crate::prelude::*;

/// Text and media of the post.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TwitterEventContent {
    /// Media attached to the post. Empty when there is none.
    pub media: Vec<TwitterMediaItem>,
    /// Text of the post, or `null` when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl TwitterEventContent {
    pub fn builder() -> TwitterEventContentBuilder {
        <TwitterEventContentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterEventContentBuilder {
    media: Option<Vec<TwitterMediaItem>>,
    text: Option<String>,
}

impl TwitterEventContentBuilder {
    pub fn media(mut self, value: Vec<TwitterMediaItem>) -> Self {
        self.media = Some(value);
        self
    }

    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TwitterEventContent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`media`](TwitterEventContentBuilder::media)
    pub fn build(self) -> Result<TwitterEventContent, BuildError> {
        Ok(TwitterEventContent {
            media: self
                .media
                .ok_or_else(|| BuildError::missing_field("media"))?,
            text: self.text,
        })
    }
}
