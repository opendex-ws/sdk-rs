pub use crate::prelude::*;

/// Query params for `GET /v2/profiles/{source}/{handle}/receipts`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProfileReceiptsQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
}

impl ProfileReceiptsQuery {
    pub fn builder() -> ProfileReceiptsQueryBuilder {
        <ProfileReceiptsQueryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileReceiptsQueryBuilder {
    chain: Option<Chain>,
}

impl ProfileReceiptsQueryBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileReceiptsQuery`].
    pub fn build(self) -> Result<ProfileReceiptsQuery, BuildError> {
        Ok(ProfileReceiptsQuery {
            chain: self.chain,
        })
    }
}
