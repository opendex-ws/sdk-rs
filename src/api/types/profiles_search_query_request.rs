pub use crate::prelude::*;

/// Query parameters for profiles_search
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProfilesSearchQueryRequest {
    /// Case-insensitive substring of the handle.
    pub q: String,
    /// Platforms to include. Accepts `sources[]=FOMO`, repeated `sources=FOMO`, and CSV `sources=FOMO,KOL`.
    pub sources: Vec<Option<String>>,
    /// Chain to search. Defaults to `SOL`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// Opaque page selector from a previous response's `nextCursor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl ProfilesSearchQueryRequest {
    pub fn builder() -> ProfilesSearchQueryRequestBuilder {
        <ProfilesSearchQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfilesSearchQueryRequestBuilder {
    q: Option<String>,
    sources: Option<Vec<Option<String>>>,
    chain: Option<Chain>,
    cursor: Option<String>,
}

impl ProfilesSearchQueryRequestBuilder {
    pub fn q(mut self, value: impl Into<String>) -> Self {
        self.q = Some(value.into());
        self
    }

    pub fn sources(mut self, value: Vec<Option<String>>) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProfilesSearchQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`q`](ProfilesSearchQueryRequestBuilder::q)
    /// - [`sources`](ProfilesSearchQueryRequestBuilder::sources)
    pub fn build(self) -> Result<ProfilesSearchQueryRequest, BuildError> {
        Ok(ProfilesSearchQueryRequest {
            q: self.q.ok_or_else(|| BuildError::missing_field("q"))?,
            sources: self
                .sources
                .ok_or_else(|| BuildError::missing_field("sources"))?,
            chain: self.chain,
            cursor: self.cursor,
        })
    }
}
