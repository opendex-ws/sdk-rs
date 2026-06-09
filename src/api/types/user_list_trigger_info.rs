pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UserListTriggerInfo {
    #[serde(rename = "callType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_type: Option<V2TokenCallType>,
    /// The caller ID that triggers this list. Format depends on `callType`:
    /// - `CALL`: a builtin caller ID from `GET /v2/callers/builtin`
    /// - `ALGO`: an algorithm caller ID
    /// - `TELEGRAM_CONNECTION`: a filter ID from `GET /v2/callers/telegram-chats`
    /// - `COPY_TRADE`: a wallet ID from `GET /v2/callers/wallets`
    #[serde(rename = "callerId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caller_id: Option<String>,
    #[serde(rename = "triggerType")]
    pub trigger_type: UserListTriggerType,
}

impl UserListTriggerInfo {
    pub fn builder() -> UserListTriggerInfoBuilder {
        <UserListTriggerInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserListTriggerInfoBuilder {
    call_type: Option<V2TokenCallType>,
    caller_id: Option<String>,
    trigger_type: Option<UserListTriggerType>,
}

impl UserListTriggerInfoBuilder {
    pub fn call_type(mut self, value: V2TokenCallType) -> Self {
        self.call_type = Some(value);
        self
    }

    pub fn caller_id(mut self, value: impl Into<String>) -> Self {
        self.caller_id = Some(value.into());
        self
    }

    pub fn trigger_type(mut self, value: UserListTriggerType) -> Self {
        self.trigger_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserListTriggerInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trigger_type`](UserListTriggerInfoBuilder::trigger_type)
    pub fn build(self) -> Result<UserListTriggerInfo, BuildError> {
        Ok(UserListTriggerInfo {
            call_type: self.call_type,
            caller_id: self.caller_id,
            trigger_type: self
                .trigger_type
                .ok_or_else(|| BuildError::missing_field("trigger_type"))?,
        })
    }
}
