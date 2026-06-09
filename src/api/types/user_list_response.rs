pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UserListResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    #[serde(default)]
    pub filter: TokenFilter,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
}

impl UserListResponse {
    pub fn builder() -> UserListResponseBuilder {
        <UserListResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserListResponseBuilder {
    avatar: Option<String>,
    filter: Option<TokenFilter>,
    id: Option<String>,
    name: Option<String>,
}

impl UserListResponseBuilder {
    pub fn avatar(mut self, value: impl Into<String>) -> Self {
        self.avatar = Some(value.into());
        self
    }

    pub fn filter(mut self, value: TokenFilter) -> Self {
        self.filter = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UserListResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`filter`](UserListResponseBuilder::filter)
    /// - [`id`](UserListResponseBuilder::id)
    /// - [`name`](UserListResponseBuilder::name)
    pub fn build(self) -> Result<UserListResponse, BuildError> {
        Ok(UserListResponse {
            avatar: self.avatar,
            filter: self
                .filter
                .ok_or_else(|| BuildError::missing_field("filter"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
