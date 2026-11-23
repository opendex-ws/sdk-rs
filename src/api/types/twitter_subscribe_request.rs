pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TwitterSubscribeRequest {
    /// ID of the author to subscribe to, from `/v2/twitter/authors`. Subscribing twice is harmless; an unknown ID returns 404.
    #[serde(rename = "authorId")]
    pub author_id: i64,
}

impl TwitterSubscribeRequest {
    pub fn builder() -> TwitterSubscribeRequestBuilder {
        <TwitterSubscribeRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterSubscribeRequestBuilder {
    author_id: Option<i64>,
}

impl TwitterSubscribeRequestBuilder {
    pub fn author_id(mut self, value: i64) -> Self {
        self.author_id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TwitterSubscribeRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`author_id`](TwitterSubscribeRequestBuilder::author_id)
    pub fn build(self) -> Result<TwitterSubscribeRequest, BuildError> {
        Ok(TwitterSubscribeRequest {
            author_id: self
                .author_id
                .ok_or_else(|| BuildError::missing_field("author_id"))?,
        })
    }
}
