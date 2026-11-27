pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SetReferrerRequest {
    /// Referral code of the user to become your referrer, either a short UUID or a username. They must be in your organization and cannot be you.
    pub code: String,
}

impl SetReferrerRequest {
    pub fn builder() -> SetReferrerRequestBuilder {
        <SetReferrerRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetReferrerRequestBuilder {
    code: Option<String>,
}

impl SetReferrerRequestBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SetReferrerRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](SetReferrerRequestBuilder::code)
    pub fn build(self) -> Result<SetReferrerRequest, BuildError> {
        Ok(SetReferrerRequest {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
        })
    }
}

