pub use crate::prelude::*;

/// Populated for `PHOTO` actions.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TwitterEventAvatarChange {
    /// Avatar after the change, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// Avatar before the change, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
}

impl TwitterEventAvatarChange {
    pub fn builder() -> TwitterEventAvatarChangeBuilder {
        <TwitterEventAvatarChangeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterEventAvatarChangeBuilder {
    after: Option<String>,
    before: Option<String>,
}

impl TwitterEventAvatarChangeBuilder {
    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    pub fn before(mut self, value: impl Into<String>) -> Self {
        self.before = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TwitterEventAvatarChange`].
    pub fn build(self) -> Result<TwitterEventAvatarChange, BuildError> {
        Ok(TwitterEventAvatarChange {
            after: self.after,
            before: self.before,
        })
    }
}
