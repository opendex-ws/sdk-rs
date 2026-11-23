pub use crate::prelude::*;

/// Content captured for an X event, with optional text and media attachments.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TwitterContent {
    /// Media items attached to the X event content. Always returned as an array; an empty array means that no media is attached.
    pub media: Vec<TwitterMediaItem>,
    /// Text accompanying the X event content, or `null` when no text was provided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl TwitterContent {
    pub fn builder() -> TwitterContentBuilder {
        <TwitterContentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterContentBuilder {
    media: Option<Vec<TwitterMediaItem>>,
    text: Option<String>,
}

impl TwitterContentBuilder {
    pub fn media(mut self, value: Vec<TwitterMediaItem>) -> Self {
        self.media = Some(value);
        self
    }

    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TwitterContent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`media`](TwitterContentBuilder::media)
    pub fn build(self) -> Result<TwitterContent, BuildError> {
        Ok(TwitterContent {
            media: self
                .media
                .ok_or_else(|| BuildError::missing_field("media"))?,
            text: self.text,
        })
    }
}
