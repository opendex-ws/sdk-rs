pub use crate::prelude::*;

/// Other tokens sharing the token's Twitter community.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SocialTwitterCommunities {
    /// How many other tokens share the community.
    pub count: i64,
    /// The other tokens themselves.
    pub tokens: Vec<SocialRelatedToken>,
}

impl SocialTwitterCommunities {
    pub fn builder() -> SocialTwitterCommunitiesBuilder {
        <SocialTwitterCommunitiesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SocialTwitterCommunitiesBuilder {
    count: Option<i64>,
    tokens: Option<Vec<SocialRelatedToken>>,
}

impl SocialTwitterCommunitiesBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn tokens(mut self, value: Vec<SocialRelatedToken>) -> Self {
        self.tokens = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SocialTwitterCommunities`].
    /// This method will fail if any of the following fields are not set:
    /// - [`count`](SocialTwitterCommunitiesBuilder::count)
    /// - [`tokens`](SocialTwitterCommunitiesBuilder::tokens)
    pub fn build(self) -> Result<SocialTwitterCommunities, BuildError> {
        Ok(SocialTwitterCommunities {
            count: self
                .count
                .ok_or_else(|| BuildError::missing_field("count"))?,
            tokens: self
                .tokens
                .ok_or_else(|| BuildError::missing_field("tokens"))?,
        })
    }
}
