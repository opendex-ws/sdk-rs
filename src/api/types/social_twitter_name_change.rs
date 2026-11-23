pub use crate::prelude::*;

/// A previous handle of the creator's Twitter account.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SocialTwitterNameChange {
    /// When the account was renamed.
    #[serde(rename = "renamedAt")]
    pub renamed_at: ReadableTimestamp,
    /// The handle used before the rename.
    pub username: String,
}

impl SocialTwitterNameChange {
    pub fn builder() -> SocialTwitterNameChangeBuilder {
        <SocialTwitterNameChangeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SocialTwitterNameChangeBuilder {
    renamed_at: Option<ReadableTimestamp>,
    username: Option<String>,
}

impl SocialTwitterNameChangeBuilder {
    pub fn renamed_at(mut self, value: ReadableTimestamp) -> Self {
        self.renamed_at = Some(value);
        self
    }

    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SocialTwitterNameChange`].
    /// This method will fail if any of the following fields are not set:
    /// - [`renamed_at`](SocialTwitterNameChangeBuilder::renamed_at)
    /// - [`username`](SocialTwitterNameChangeBuilder::username)
    pub fn build(self) -> Result<SocialTwitterNameChange, BuildError> {
        Ok(SocialTwitterNameChange {
            renamed_at: self
                .renamed_at
                .ok_or_else(|| BuildError::missing_field("renamed_at"))?,
            username: self
                .username
                .ok_or_else(|| BuildError::missing_field("username"))?,
        })
    }
}
