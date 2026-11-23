pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FundingIdentity {
    #[serde(rename = "organizationId")]
    pub organization_id: String,
    #[serde(rename = "userId")]
    pub user_id: String,
}

impl FundingIdentity {
    pub fn builder() -> FundingIdentityBuilder {
        <FundingIdentityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FundingIdentityBuilder {
    organization_id: Option<String>,
    user_id: Option<String>,
}

impl FundingIdentityBuilder {
    pub fn organization_id(mut self, value: impl Into<String>) -> Self {
        self.organization_id = Some(value.into());
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`FundingIdentity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`organization_id`](FundingIdentityBuilder::organization_id)
    /// - [`user_id`](FundingIdentityBuilder::user_id)
    pub fn build(self) -> Result<FundingIdentity, BuildError> {
        Ok(FundingIdentity {
            organization_id: self
                .organization_id
                .ok_or_else(|| BuildError::missing_field("organization_id"))?,
            user_id: self
                .user_id
                .ok_or_else(|| BuildError::missing_field("user_id"))?,
        })
    }
}
