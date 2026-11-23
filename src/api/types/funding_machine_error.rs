pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FundingMachineError {
    pub code: String,
    pub retryable: bool,
}

impl FundingMachineError {
    pub fn builder() -> FundingMachineErrorBuilder {
        <FundingMachineErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FundingMachineErrorBuilder {
    code: Option<String>,
    retryable: Option<bool>,
}

impl FundingMachineErrorBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn retryable(mut self, value: bool) -> Self {
        self.retryable = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FundingMachineError`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](FundingMachineErrorBuilder::code)
    /// - [`retryable`](FundingMachineErrorBuilder::retryable)
    pub fn build(self) -> Result<FundingMachineError, BuildError> {
        Ok(FundingMachineError {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            retryable: self
                .retryable
                .ok_or_else(|| BuildError::missing_field("retryable"))?,
        })
    }
}
