pub use crate::prelude::*;

/// Query parameters for referral_resolve_code
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReferralResolveCodeQueryRequest {
    /// Username or short UUID to resolve. A short UUID resolves as a user ID, anything else as a case-insensitive username.
    pub code: String,
}

impl ReferralResolveCodeQueryRequest {
    pub fn builder() -> ReferralResolveCodeQueryRequestBuilder {
        <ReferralResolveCodeQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReferralResolveCodeQueryRequestBuilder {
    code: Option<String>,
}

impl ReferralResolveCodeQueryRequestBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ReferralResolveCodeQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](ReferralResolveCodeQueryRequestBuilder::code)
    pub fn build(self) -> Result<ReferralResolveCodeQueryRequest, BuildError> {
        Ok(ReferralResolveCodeQueryRequest {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
        })
    }
}

