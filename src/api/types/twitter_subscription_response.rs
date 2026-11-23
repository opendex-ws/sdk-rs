pub use crate::prelude::*;

/// Response identifying the X (Twitter) author associated with the subscription.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TwitterSubscriptionResponse {
    /// The author the caller is now subscribed to.
    pub author: TwitterAuthor,
}

impl TwitterSubscriptionResponse {
    pub fn builder() -> TwitterSubscriptionResponseBuilder {
        <TwitterSubscriptionResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterSubscriptionResponseBuilder {
    author: Option<TwitterAuthor>,
}

impl TwitterSubscriptionResponseBuilder {
    pub fn author(mut self, value: TwitterAuthor) -> Self {
        self.author = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TwitterSubscriptionResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`author`](TwitterSubscriptionResponseBuilder::author)
    pub fn build(self) -> Result<TwitterSubscriptionResponse, BuildError> {
        Ok(TwitterSubscriptionResponse {
            author: self
                .author
                .ok_or_else(|| BuildError::missing_field("author"))?,
        })
    }
}
