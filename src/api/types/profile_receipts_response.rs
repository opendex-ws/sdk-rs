pub use crate::prelude::*;

/// Response of `GET /v2/profiles/{source}/{handle}/receipts`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProfileReceiptsResponse {
    #[serde(flatten)]
    pub profile_identity_fields: ProfileIdentity,
    /// Newest post first.
    pub items: Vec<ProfileReceipt>,
    pub summary: ProfileReceipts,
}

impl ProfileReceiptsResponse {
    pub fn builder() -> ProfileReceiptsResponseBuilder {
        <ProfileReceiptsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileReceiptsResponseBuilder {
    profile_identity_fields: Option<ProfileIdentity>,
    items: Option<Vec<ProfileReceipt>>,
    summary: Option<ProfileReceipts>,
}

impl ProfileReceiptsResponseBuilder {
    pub fn profile_identity_fields(mut self, value: ProfileIdentity) -> Self {
        self.profile_identity_fields = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<ProfileReceipt>) -> Self {
        self.items = Some(value);
        self
    }

    pub fn summary(mut self, value: ProfileReceipts) -> Self {
        self.summary = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileReceiptsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`profile_identity_fields`](ProfileReceiptsResponseBuilder::profile_identity_fields)
    /// - [`items`](ProfileReceiptsResponseBuilder::items)
    /// - [`summary`](ProfileReceiptsResponseBuilder::summary)
    pub fn build(self) -> Result<ProfileReceiptsResponse, BuildError> {
        Ok(ProfileReceiptsResponse {
            profile_identity_fields: self
                .profile_identity_fields
                .ok_or_else(|| BuildError::missing_field("profile_identity_fields"))?,
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
            summary: self
                .summary
                .ok_or_else(|| BuildError::missing_field("summary"))?,
        })
    }
}
