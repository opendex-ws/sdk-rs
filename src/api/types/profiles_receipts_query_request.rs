pub use crate::prelude::*;

/// Query parameters for profiles_receipts
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProfilesReceiptsQueryRequest {
    /// Chain to read. Defaults to `SOL`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
}

impl ProfilesReceiptsQueryRequest {
    pub fn builder() -> ProfilesReceiptsQueryRequestBuilder {
        <ProfilesReceiptsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfilesReceiptsQueryRequestBuilder {
    chain: Option<Chain>,
}

impl ProfilesReceiptsQueryRequestBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfilesReceiptsQueryRequest`].
    pub fn build(self) -> Result<ProfilesReceiptsQueryRequest, BuildError> {
        Ok(ProfilesReceiptsQueryRequest {
            chain: self.chain,
        })
    }
}

