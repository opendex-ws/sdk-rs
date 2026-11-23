pub use crate::prelude::*;

/// Typed failure body. `retryAt` appears only when the failure names a time.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FundingFailure {
    pub code: String,
    /// Why the user is not eligible, when the code is `ineligible`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(rename = "retryAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_at: Option<String>,
    pub retryable: bool,
}

impl FundingFailure {
    pub fn builder() -> FundingFailureBuilder {
        <FundingFailureBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FundingFailureBuilder {
    code: Option<String>,
    reason: Option<String>,
    retry_at: Option<String>,
    retryable: Option<bool>,
}

impl FundingFailureBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    pub fn retry_at(mut self, value: impl Into<String>) -> Self {
        self.retry_at = Some(value.into());
        self
    }

    pub fn retryable(mut self, value: bool) -> Self {
        self.retryable = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FundingFailure`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](FundingFailureBuilder::code)
    /// - [`retryable`](FundingFailureBuilder::retryable)
    pub fn build(self) -> Result<FundingFailure, BuildError> {
        Ok(FundingFailure {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            reason: self.reason,
            retry_at: self.retry_at,
            retryable: self
                .retryable
                .ok_or_else(|| BuildError::missing_field("retryable"))?,
        })
    }
}
