pub use crate::prelude::*;

/// A Telegram sender identified by a numeric sender ID and display name. Returned in sender lists and chat-filter sender restrictions.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TgSenderEntry {
    /// Telegram's numeric ID for the sender.
    #[serde(rename = "senderId")]
    pub sender_id: i64,
    /// Display name of the sender.
    #[serde(rename = "senderName")]
    pub sender_name: String,
}

impl TgSenderEntry {
    pub fn builder() -> TgSenderEntryBuilder {
        <TgSenderEntryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgSenderEntryBuilder {
    sender_id: Option<i64>,
    sender_name: Option<String>,
}

impl TgSenderEntryBuilder {
    pub fn sender_id(mut self, value: i64) -> Self {
        self.sender_id = Some(value);
        self
    }

    pub fn sender_name(mut self, value: impl Into<String>) -> Self {
        self.sender_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TgSenderEntry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sender_id`](TgSenderEntryBuilder::sender_id)
    /// - [`sender_name`](TgSenderEntryBuilder::sender_name)
    pub fn build(self) -> Result<TgSenderEntry, BuildError> {
        Ok(TgSenderEntry {
            sender_id: self
                .sender_id
                .ok_or_else(|| BuildError::missing_field("sender_id"))?,
            sender_name: self
                .sender_name
                .ok_or_else(|| BuildError::missing_field("sender_name"))?,
        })
    }
}
