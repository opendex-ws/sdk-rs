pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TelegramSender {
    #[serde(rename = "senderId")]
    #[serde(default)]
    pub sender_id: i64,
    #[serde(rename = "senderName")]
    #[serde(default)]
    pub sender_name: String,
}

impl TelegramSender {
    pub fn builder() -> TelegramSenderBuilder {
        <TelegramSenderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TelegramSenderBuilder {
    sender_id: Option<i64>,
    sender_name: Option<String>,
}

impl TelegramSenderBuilder {
    pub fn sender_id(mut self, value: i64) -> Self {
        self.sender_id = Some(value);
        self
    }

    pub fn sender_name(mut self, value: impl Into<String>) -> Self {
        self.sender_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TelegramSender`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sender_id`](TelegramSenderBuilder::sender_id)
    /// - [`sender_name`](TelegramSenderBuilder::sender_name)
    pub fn build(self) -> Result<TelegramSender, BuildError> {
        Ok(TelegramSender {
            sender_id: self
                .sender_id
                .ok_or_else(|| BuildError::missing_field("sender_id"))?,
            sender_name: self
                .sender_name
                .ok_or_else(|| BuildError::missing_field("sender_name"))?,
        })
    }
}
