pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReferralCodeResponse {
    #[serde(default)]
    pub code: String,
    #[serde(rename = "isUsername")]
    #[serde(default)]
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
