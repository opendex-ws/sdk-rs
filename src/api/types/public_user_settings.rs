pub use crate::prelude::*;

/// Public user settings indicating whether the user is anonymous. When no setting is stored, `anonymous` defaults to `false`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PublicUserSettings {
    /// Whether the user is hidden from public profile lookup and username search. They can still fetch their own profile.
    pub anonymous: bool,
}

impl PublicUserSettings {
    pub fn builder() -> PublicUserSettingsBuilder {
        <PublicUserSettingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PublicUserSettingsBuilder {
    anonymous: Option<bool>,
}

impl PublicUserSettingsBuilder {
    pub fn anonymous(mut self, value: bool) -> Self {
        self.anonymous = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PublicUserSettings`].
    /// This method will fail if any of the following fields are not set:
    /// - [`anonymous`](PublicUserSettingsBuilder::anonymous)
    pub fn build(self) -> Result<PublicUserSettings, BuildError> {
        Ok(PublicUserSettings {
            anonymous: self
                .anonymous
                .ok_or_else(|| BuildError::missing_field("anonymous"))?,
        })
    }
}
