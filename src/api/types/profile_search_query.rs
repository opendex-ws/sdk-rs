pub use crate::prelude::*;

/// Query params for `GET /v2/profiles/search`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProfileSearchQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// Opaque page selector from a previous response's `nextCursor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Case-insensitive substring of the handle.
    pub q: String,
    /// Platforms to include. Accepts `sources[]=FOMO`, repeated `sources=FOMO`, and CSV `sources=FOMO,KOL`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<Vec<String>>,
}

impl ProfileSearchQuery {
    pub fn builder() -> ProfileSearchQueryBuilder {
        <ProfileSearchQueryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileSearchQueryBuilder {
    chain: Option<Chain>,
    cursor: Option<String>,
    q: Option<String>,
    sources: Option<Vec<String>>,
}

impl ProfileSearchQueryBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn q(mut self, value: impl Into<String>) -> Self {
        self.q = Some(value.into());
        self
    }

    pub fn sources(mut self, value: Vec<String>) -> Self {
        self.sources = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileSearchQuery`].
    /// This method will fail if any of the following fields are not set:
    /// - [`q`](ProfileSearchQueryBuilder::q)
    pub fn build(self) -> Result<ProfileSearchQuery, BuildError> {
        Ok(ProfileSearchQuery {
            chain: self.chain,
            cursor: self.cursor,
            q: self.q.ok_or_else(|| BuildError::missing_field("q"))?,
            sources: self.sources,
        })
    }
}
