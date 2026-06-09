pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WsBuiltinTokenCallSenderMeta {
    #[serde(rename = "callerId")]
    #[serde(default)]
    pub caller_id: String,
    #[serde(rename = "channelName")]
    #[serde(default)]
    pub channel_name: String,
}

impl WsBuiltinTokenCallSenderMeta {
    pub fn builder() -> WsBuiltinTokenCallSenderMetaBuilder {
        <WsBuiltinTokenCallSenderMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBuiltinTokenCallSenderMetaBuilder {
    caller_id: Option<String>,
    channel_name: Option<String>,
}

impl WsBuiltinTokenCallSenderMetaBuilder {
    pub fn caller_id(mut self, value: impl Into<String>) -> Self {
        self.caller_id = Some(value.into());
        self
    }

    pub fn channel_name(mut self, value: impl Into<String>) -> Self {
        self.channel_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBuiltinTokenCallSenderMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`caller_id`](WsBuiltinTokenCallSenderMetaBuilder::caller_id)
    /// - [`channel_name`](WsBuiltinTokenCallSenderMetaBuilder::channel_name)
    pub fn build(self) -> Result<WsBuiltinTokenCallSenderMeta, BuildError> {
        Ok(WsBuiltinTokenCallSenderMeta {
            caller_id: self
                .caller_id
                .ok_or_else(|| BuildError::missing_field("caller_id"))?,
            channel_name: self
                .channel_name
                .ok_or_else(|| BuildError::missing_field("channel_name"))?,
        })
    }
}
