pub use crate::prelude::*;

/// Request body for creating a new user list.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateUserListRequest {
    /// Optional avatar photo ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    /// Token filters to apply. Tokens matching all filters will appear in the list.
    #[serde(default)]
    pub filter: TokenFilter,
    /// Display name for the user list.
    #[serde(default)]
    pub name: String,
}

impl CreateUserListRequest {
    pub fn builder() -> CreateUserListRequestBuilder {
        <CreateUserListRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateUserListRequestBuilder {
    avatar: Option<String>,
    filter: Option<TokenFilter>,
    name: Option<String>,
}

impl CreateUserListRequestBuilder {
    pub fn avatar(mut self, value: impl Into<String>) -> Self {
        self.avatar = Some(value.into());
        self
    }

    pub fn filter(mut self, value: TokenFilter) -> Self {
        self.filter = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateUserListRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`filter`](CreateUserListRequestBuilder::filter)
    /// - [`name`](CreateUserListRequestBuilder::name)
    pub fn build(self) -> Result<CreateUserListRequest, BuildError> {
        Ok(CreateUserListRequest {
            avatar: self.avatar,
            filter: self
                .filter
                .ok_or_else(|| BuildError::missing_field("filter"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
