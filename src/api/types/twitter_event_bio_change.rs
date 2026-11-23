pub use crate::prelude::*;

/// Populated for `DESCRIPTION` actions.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TwitterEventBioChange {
    /// Bio after the change, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// Bio before the change, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
}

impl TwitterEventBioChange {
    pub fn builder() -> TwitterEventBioChangeBuilder {
        <TwitterEventBioChangeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterEventBioChangeBuilder {
    after: Option<String>,
    before: Option<String>,
}

impl TwitterEventBioChangeBuilder {
    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    pub fn before(mut self, value: impl Into<String>) -> Self {
        self.before = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TwitterEventBioChange`].
    pub fn build(self) -> Result<TwitterEventBioChange, BuildError> {
        Ok(TwitterEventBioChange {
            after: self.after,
            before: self.before,
        })
    }
}
