pub use crate::prelude::*;

/// The user matched by a referral code, identified by their UUID and, when set, their username.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ResolvedReferralResponse {
    /// UUID of the user the code resolves to.
    #[serde(rename = "userId")]
    pub user_id: String,
    /// Username of the matched user, when they have one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
}

impl ResolvedReferralResponse {
    pub fn builder() -> ResolvedReferralResponseBuilder {
        <ResolvedReferralResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResolvedReferralResponseBuilder {
    user_id: Option<String>,
    username: Option<String>,
}

impl ResolvedReferralResponseBuilder {
    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ResolvedReferralResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`user_id`](ResolvedReferralResponseBuilder::user_id)
    pub fn build(self) -> Result<ResolvedReferralResponse, BuildError> {
        Ok(ResolvedReferralResponse {
            user_id: self
                .user_id
                .ok_or_else(|| BuildError::missing_field("user_id"))?,
            username: self.username,
        })
    }
}
