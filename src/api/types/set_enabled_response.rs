pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SetEnabledResponse {
    #[serde(rename = "chatId")]
    #[serde(default)]
    pub chat_id: i64,
    #[serde(default)]
    pub enabled: bool,
}

impl SetEnabledResponse {
    pub fn builder() -> SetEnabledResponseBuilder {
        <SetEnabledResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetEnabledResponseBuilder {
    chat_id: Option<i64>,
    enabled: Option<bool>,
}

impl SetEnabledResponseBuilder {
    pub fn chat_id(mut self, value: i64) -> Self {
        self.chat_id = Some(value);
        self
    }

    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SetEnabledResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chat_id`](SetEnabledResponseBuilder::chat_id)
    /// - [`enabled`](SetEnabledResponseBuilder::enabled)
    pub fn build(self) -> Result<SetEnabledResponse, BuildError> {
        Ok(SetEnabledResponse {
            chat_id: self
                .chat_id
                .ok_or_else(|| BuildError::missing_field("chat_id"))?,
            enabled: self
                .enabled
                .ok_or_else(|| BuildError::missing_field("enabled"))?,
        })
    }
}
