pub use crate::prelude::*;

/// The authenticated user's referral identifier and whether it is their username or a separate referral code.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReferralCodeResponse {
    /// The user's referral code, which is their username when they have one.
    pub code: String,
    /// Whether `code` is the user's username rather than a generated code.
    #[serde(rename = "isUsername")]
    pub is_username: bool,
}

impl ReferralCodeResponse {
    pub fn builder() -> ReferralCodeResponseBuilder {
        <ReferralCodeResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReferralCodeResponseBuilder {
    code: Option<String>,
    is_username: Option<bool>,
}

impl ReferralCodeResponseBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn is_username(mut self, value: bool) -> Self {
        self.is_username = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReferralCodeResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](ReferralCodeResponseBuilder::code)
    /// - [`is_username`](ReferralCodeResponseBuilder::is_username)
    pub fn build(self) -> Result<ReferralCodeResponse, BuildError> {
        Ok(ReferralCodeResponse {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            is_username: self
                .is_username
                .ok_or_else(|| BuildError::missing_field("is_username"))?,
        })
    }
}
