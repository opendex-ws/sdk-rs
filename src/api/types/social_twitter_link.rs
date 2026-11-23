pub use crate::prelude::*;

/// A Twitter link, which may point at an account or at a single post.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SocialTwitterLink {
    /// Twitter handle, set only when the link points at an account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handle: Option<String>,
    /// Link to the account or post. Always resolvable.
    pub url: String,
}

impl SocialTwitterLink {
    pub fn builder() -> SocialTwitterLinkBuilder {
        <SocialTwitterLinkBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SocialTwitterLinkBuilder {
    handle: Option<String>,
    url: Option<String>,
}

impl SocialTwitterLinkBuilder {
    pub fn handle(mut self, value: impl Into<String>) -> Self {
        self.handle = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SocialTwitterLink`].
    /// This method will fail if any of the following fields are not set:
    /// - [`url`](SocialTwitterLinkBuilder::url)
    pub fn build(self) -> Result<SocialTwitterLink, BuildError> {
        Ok(SocialTwitterLink {
            handle: self.handle,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
        })
    }
}
