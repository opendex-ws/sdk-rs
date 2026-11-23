pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TgLoginCompleteRequest {
    /// Two-step verification password. A missing or wrong password fails the login with HTTP 400.
    #[serde(rename = "cloudPassword")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_password: Option<String>,
    /// Verification code from Telegram, as a string so that leading zeros survive.
    pub code: String,
    /// Same phone number used to start the login. Logging in with a different one deletes the existing chats and filters.
    #[serde(rename = "phoneNumber")]
    pub phone_number: String,
}

impl TgLoginCompleteRequest {
    pub fn builder() -> TgLoginCompleteRequestBuilder {
        <TgLoginCompleteRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgLoginCompleteRequestBuilder {
    cloud_password: Option<String>,
    code: Option<String>,
    phone_number: Option<String>,
}

impl TgLoginCompleteRequestBuilder {
    pub fn cloud_password(mut self, value: impl Into<String>) -> Self {
        self.cloud_password = Some(value.into());
        self
    }

    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn phone_number(mut self, value: impl Into<String>) -> Self {
        self.phone_number = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TgLoginCompleteRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](TgLoginCompleteRequestBuilder::code)
    /// - [`phone_number`](TgLoginCompleteRequestBuilder::phone_number)
    pub fn build(self) -> Result<TgLoginCompleteRequest, BuildError> {
        Ok(TgLoginCompleteRequest {
            cloud_password: self.cloud_password,
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            phone_number: self
                .phone_number
                .ok_or_else(|| BuildError::missing_field("phone_number"))?,
        })
    }
}
