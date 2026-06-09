pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserListCaller {
    /// The user list identifier. Use this value as `identifier` with `type: USER_LIST` when creating an autobuy bot via `POST /v2/autobuy`.
    #[serde(default)]
    pub id: String,
    #[serde(rename = "isActive")]
    #[serde(default)]
    pub is_active: bool,
    #[serde(default)]
    pub name: String,
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
    /// Telegram sender IDs this list filters by. These are sender IDs from `GET /v2/callers/senders`.
    /// If empty or null, the list accepts calls from all senders.
    #[serde(rename = "senderFilter")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_filter: Option<Vec<i64>>,
    #[serde(default)]
    pub triggers: Vec<UserListTriggerInfo>,
}

impl UserListCaller {
    pub fn builder() -> UserListCallerBuilder {
        <UserListCallerBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserListCallerBuilder {
    id: Option<String>,
    is_active: Option<bool>,
    name: Option<String>,
    photo_id: Option<String>,
    sender_filter: Option<Vec<i64>>,
    triggers: Option<Vec<UserListTriggerInfo>>,
}

impl UserListCallerBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn is_active(mut self, value: bool) -> Self {
        self.is_active = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn photo_id(mut self, value: impl Into<String>) -> Self {
        self.photo_id = Some(value.into());
        self
    }

    pub fn sender_filter(mut self, value: Vec<i64>) -> Self {
        self.sender_filter = Some(value);
        self
    }

    pub fn triggers(mut self, value: Vec<UserListTriggerInfo>) -> Self {
        self.triggers = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserListCaller`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](UserListCallerBuilder::id)
    /// - [`is_active`](UserListCallerBuilder::is_active)
    /// - [`name`](UserListCallerBuilder::name)
    /// - [`triggers`](UserListCallerBuilder::triggers)
    pub fn build(self) -> Result<UserListCaller, BuildError> {
        Ok(UserListCaller {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            is_active: self
                .is_active
                .ok_or_else(|| BuildError::missing_field("is_active"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            photo_id: self.photo_id,
            sender_filter: self.sender_filter,
            triggers: self
                .triggers
                .ok_or_else(|| BuildError::missing_field("triggers"))?,
        })
    }
}
