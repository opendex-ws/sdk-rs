pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SetUsernameRequest {
    /// Username to assign. 4 to 32 ASCII characters, no whitespace, unique within the organization.
    pub username: String,
}

impl SetUsernameRequest {
    pub fn builder() -> SetUsernameRequestBuilder {
        <SetUsernameRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetUsernameRequestBuilder {
    username: Option<String>,
}

impl SetUsernameRequestBuilder {
    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SetUsernameRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`username`](SetUsernameRequestBuilder::username)
    pub fn build(self) -> Result<SetUsernameRequest, BuildError> {
        Ok(SetUsernameRequest {
            username: self
                .username
                .ok_or_else(|| BuildError::missing_field("username"))?,
        })
    }
}
