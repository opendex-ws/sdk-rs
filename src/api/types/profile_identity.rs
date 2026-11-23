pub use crate::prelude::*;

/// Who the profile is about. Shared by the full profile, search rows and the
/// receipts list.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ProfileIdentity {
    /// Chain the analytics were read from.
    pub chain: ProfileIdentityChain,
    /// How sure the API is that the analytics belong to the handle.
    pub confidence: ProfileIdentityConfidence,
    /// Display name, when the platform has one distinct from the handle.
    #[serde(rename = "displayName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// The handle as stored on the wallet label.
    pub handle: String,
    /// Avatar key, same as `WalletLabelInfo.photoId`.
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
    /// Platform the handle belongs to.
    pub source: ProfileIdentitySource,
    /// `true` when `confidence` is not `LABEL_ONLY`.
    pub verified: bool,
}

impl ProfileIdentity {
    pub fn builder() -> ProfileIdentityBuilder {
        <ProfileIdentityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileIdentityBuilder {
    chain: Option<ProfileIdentityChain>,
    confidence: Option<ProfileIdentityConfidence>,
    display_name: Option<String>,
    handle: Option<String>,
    photo_id: Option<String>,
    source: Option<ProfileIdentitySource>,
    verified: Option<bool>,
}

impl ProfileIdentityBuilder {
    pub fn chain(mut self, value: ProfileIdentityChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn confidence(mut self, value: ProfileIdentityConfidence) -> Self {
        self.confidence = Some(value);
        self
    }

    pub fn display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = Some(value.into());
        self
    }

    pub fn handle(mut self, value: impl Into<String>) -> Self {
        self.handle = Some(value.into());
        self
    }

    pub fn photo_id(mut self, value: impl Into<String>) -> Self {
        self.photo_id = Some(value.into());
        self
    }

    pub fn source(mut self, value: ProfileIdentitySource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn verified(mut self, value: bool) -> Self {
        self.verified = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileIdentity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](ProfileIdentityBuilder::chain)
    /// - [`confidence`](ProfileIdentityBuilder::confidence)
    /// - [`handle`](ProfileIdentityBuilder::handle)
    /// - [`source`](ProfileIdentityBuilder::source)
    /// - [`verified`](ProfileIdentityBuilder::verified)
    pub fn build(self) -> Result<ProfileIdentity, BuildError> {
        Ok(ProfileIdentity {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            confidence: self
                .confidence
                .ok_or_else(|| BuildError::missing_field("confidence"))?,
            display_name: self.display_name,
            handle: self
                .handle
                .ok_or_else(|| BuildError::missing_field("handle"))?,
            photo_id: self.photo_id,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
            verified: self
                .verified
                .ok_or_else(|| BuildError::missing_field("verified"))?,
        })
    }
}
