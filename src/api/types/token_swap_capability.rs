pub use crate::prelude::*;

/// Catalog evidence only. Each action still needs exact route validation.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenSwapCapability {
    pub disabled: bool,
    pub displayable: bool,
    pub executable: bool,
    pub observed: bool,
    pub quotable: bool,
    pub reason: String,
    pub simulatable: bool,
}

impl TokenSwapCapability {
    pub fn builder() -> TokenSwapCapabilityBuilder {
        <TokenSwapCapabilityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSwapCapabilityBuilder {
    disabled: Option<bool>,
    displayable: Option<bool>,
    executable: Option<bool>,
    observed: Option<bool>,
    quotable: Option<bool>,
    reason: Option<String>,
    simulatable: Option<bool>,
}

impl TokenSwapCapabilityBuilder {
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = Some(value);
        self
    }

    pub fn displayable(mut self, value: bool) -> Self {
        self.displayable = Some(value);
        self
    }

    pub fn executable(mut self, value: bool) -> Self {
        self.executable = Some(value);
        self
    }

    pub fn observed(mut self, value: bool) -> Self {
        self.observed = Some(value);
        self
    }

    pub fn quotable(mut self, value: bool) -> Self {
        self.quotable = Some(value);
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    pub fn simulatable(mut self, value: bool) -> Self {
        self.simulatable = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenSwapCapability`].
    /// This method will fail if any of the following fields are not set:
    /// - [`disabled`](TokenSwapCapabilityBuilder::disabled)
    /// - [`displayable`](TokenSwapCapabilityBuilder::displayable)
    /// - [`executable`](TokenSwapCapabilityBuilder::executable)
    /// - [`observed`](TokenSwapCapabilityBuilder::observed)
    /// - [`quotable`](TokenSwapCapabilityBuilder::quotable)
    /// - [`reason`](TokenSwapCapabilityBuilder::reason)
    /// - [`simulatable`](TokenSwapCapabilityBuilder::simulatable)
    pub fn build(self) -> Result<TokenSwapCapability, BuildError> {
        Ok(TokenSwapCapability {
            disabled: self
                .disabled
                .ok_or_else(|| BuildError::missing_field("disabled"))?,
            displayable: self
                .displayable
                .ok_or_else(|| BuildError::missing_field("displayable"))?,
            executable: self
                .executable
                .ok_or_else(|| BuildError::missing_field("executable"))?,
            observed: self
                .observed
                .ok_or_else(|| BuildError::missing_field("observed"))?,
            quotable: self
                .quotable
                .ok_or_else(|| BuildError::missing_field("quotable"))?,
            reason: self
                .reason
                .ok_or_else(|| BuildError::missing_field("reason"))?,
            simulatable: self
                .simulatable
                .ok_or_else(|| BuildError::missing_field("simulatable"))?,
        })
    }
}
