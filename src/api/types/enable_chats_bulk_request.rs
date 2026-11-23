pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EnableChatsBulkRequest {
    /// Telegram chat IDs to enable, 1 to 50 of them. Repeats are dropped.
    #[serde(rename = "chatIds")]
    pub chat_ids: Vec<i64>,
}

impl EnableChatsBulkRequest {
    pub fn builder() -> EnableChatsBulkRequestBuilder {
        <EnableChatsBulkRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EnableChatsBulkRequestBuilder {
    chat_ids: Option<Vec<i64>>,
}

impl EnableChatsBulkRequestBuilder {
    pub fn chat_ids(mut self, value: Vec<i64>) -> Self {
        self.chat_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EnableChatsBulkRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chat_ids`](EnableChatsBulkRequestBuilder::chat_ids)
    pub fn build(self) -> Result<EnableChatsBulkRequest, BuildError> {
        Ok(EnableChatsBulkRequest {
            chat_ids: self
                .chat_ids
                .ok_or_else(|| BuildError::missing_field("chat_ids"))?,
        })
    }
}
