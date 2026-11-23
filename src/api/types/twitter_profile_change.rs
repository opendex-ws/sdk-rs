pub use crate::prelude::*;

/// Before-and-after values for a Twitter profile avatar or biography change. Returned as `avatarChange` for PHOTO events and `bioChange` for DESCRIPTION events.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TwitterProfileChange {
    /// Avatar value or biography text after the profile change. Returns `null` when the value is missing or unavailable; an empty string remains distinct from `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// Avatar value or biography text before the profile change. Returns `null` when the value is missing or unavailable; an empty string remains distinct from `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
}

impl TwitterProfileChange {
    pub fn builder() -> TwitterProfileChangeBuilder {
        <TwitterProfileChangeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterProfileChangeBuilder {
    after: Option<String>,
    before: Option<String>,
}

impl TwitterProfileChangeBuilder {
    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    pub fn before(mut self, value: impl Into<String>) -> Self {
        self.before = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TwitterProfileChange`].
    pub fn build(self) -> Result<TwitterProfileChange, BuildError> {
        Ok(TwitterProfileChange {
            after: self.after,
            before: self.before,
        })
    }
}
