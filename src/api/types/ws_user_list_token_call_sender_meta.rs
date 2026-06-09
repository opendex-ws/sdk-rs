pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsUserListTokenCallSenderMeta {
    #[serde(rename = "listName")]
    #[serde(default)]
    pub list_name: String,
    pub trigger: WsUserListTrigger,
    #[serde(rename = "triggerName")]
    #[serde(default)]
    pub trigger_name: String,
    #[serde(rename = "userListId")]
    #[serde(default)]
    pub user_list_id: String,
}

impl WsUserListTokenCallSenderMeta {
    pub fn builder() -> WsUserListTokenCallSenderMetaBuilder {
        <WsUserListTokenCallSenderMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserListTokenCallSenderMetaBuilder {
    list_name: Option<String>,
    trigger: Option<WsUserListTrigger>,
    trigger_name: Option<String>,
    user_list_id: Option<String>,
}

impl WsUserListTokenCallSenderMetaBuilder {
    pub fn list_name(mut self, value: impl Into<String>) -> Self {
        self.list_name = Some(value.into());
        self
    }

    pub fn trigger(mut self, value: WsUserListTrigger) -> Self {
        self.trigger = Some(value);
        self
    }

    pub fn trigger_name(mut self, value: impl Into<String>) -> Self {
        self.trigger_name = Some(value.into());
        self
    }

    pub fn user_list_id(mut self, value: impl Into<String>) -> Self {
        self.user_list_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsUserListTokenCallSenderMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`list_name`](WsUserListTokenCallSenderMetaBuilder::list_name)
    /// - [`trigger`](WsUserListTokenCallSenderMetaBuilder::trigger)
    /// - [`trigger_name`](WsUserListTokenCallSenderMetaBuilder::trigger_name)
    /// - [`user_list_id`](WsUserListTokenCallSenderMetaBuilder::user_list_id)
    pub fn build(self) -> Result<WsUserListTokenCallSenderMeta, BuildError> {
        Ok(WsUserListTokenCallSenderMeta {
            list_name: self
                .list_name
                .ok_or_else(|| BuildError::missing_field("list_name"))?,
            trigger: self
                .trigger
                .ok_or_else(|| BuildError::missing_field("trigger"))?,
            trigger_name: self
                .trigger_name
                .ok_or_else(|| BuildError::missing_field("trigger_name"))?,
            user_list_id: self
                .user_list_id
                .ok_or_else(|| BuildError::missing_field("user_list_id"))?,
        })
    }
}
