pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TgLoginStartRequest {
    /// International Telegram phone number, including its country code (for example, `+1234567890`).
    #[serde(rename = "phoneNumber")]
    pub phone_number: String,
}

impl TgLoginStartRequest {
    pub fn builder() -> TgLoginStartRequestBuilder {
        <TgLoginStartRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgLoginStartRequestBuilder {
    phone_number: Option<String>,
}

impl TgLoginStartRequestBuilder {
    pub fn phone_number(mut self, value: impl Into<String>) -> Self {
        self.phone_number = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TgLoginStartRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`phone_number`](TgLoginStartRequestBuilder::phone_number)
    pub fn build(self) -> Result<TgLoginStartRequest, BuildError> {
        Ok(TgLoginStartRequest {
            phone_number: self
                .phone_number
                .ok_or_else(|| BuildError::missing_field("phone_number"))?,
        })
    }
}
