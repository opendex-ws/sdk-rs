pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LoginRequest {
    #[serde(rename = "phoneNumber")]
    #[serde(default)]
    pub phone_number: String,
}

impl LoginRequest {
    pub fn builder() -> LoginRequestBuilder {
        <LoginRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LoginRequestBuilder {
    phone_number: Option<String>,
}

impl LoginRequestBuilder {
    pub fn phone_number(mut self, value: impl Into<String>) -> Self {
        self.phone_number = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`LoginRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`phone_number`](LoginRequestBuilder::phone_number)
    pub fn build(self) -> Result<LoginRequest, BuildError> {
        Ok(LoginRequest {
            phone_number: self
                .phone_number
                .ok_or_else(|| BuildError::missing_field("phone_number"))?,
        })
    }
}
