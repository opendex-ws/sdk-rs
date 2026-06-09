pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct VerifyLoginRequest {
    #[serde(rename = "cloudPassword")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_password: Option<String>,
    #[serde(default)]
    pub code: String,
    #[serde(rename = "phoneNumber")]
    #[serde(default)]
    pub phone_number: String,
}

impl VerifyLoginRequest {
    pub fn builder() -> VerifyLoginRequestBuilder {
        <VerifyLoginRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VerifyLoginRequestBuilder {
    cloud_password: Option<String>,
    code: Option<String>,
    phone_number: Option<String>,
}

impl VerifyLoginRequestBuilder {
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

    /// Consumes the builder and constructs a [`VerifyLoginRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](VerifyLoginRequestBuilder::code)
    /// - [`phone_number`](VerifyLoginRequestBuilder::phone_number)
    pub fn build(self) -> Result<VerifyLoginRequest, BuildError> {
        Ok(VerifyLoginRequest {
            cloud_password: self.cloud_password,
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            phone_number: self
                .phone_number
                .ok_or_else(|| BuildError::missing_field("phone_number"))?,
        })
    }
}
