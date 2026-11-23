pub use crate::prelude::*;

/// Catalog evidence only. Each action still needs exact route validation.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenSnapshotBaseCapability {
    pub disabled: bool,
    pub displayable: bool,
    pub executable: bool,
    pub observed: bool,
    pub quotable: bool,
    pub reason: String,
    pub simulatable: bool,
}

impl TokenSnapshotBaseCapability {
    pub fn builder() -> TokenSnapshotBaseCapabilityBuilder {
        <TokenSnapshotBaseCapabilityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSnapshotBaseCapabilityBuilder {
    disabled: Option<bool>,
    displayable: Option<bool>,
    executable: Option<bool>,
    observed: Option<bool>,
    quotable: Option<bool>,
    reason: Option<String>,
    simulatable: Option<bool>,
}

impl TokenSnapshotBaseCapabilityBuilder {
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

    /// Consumes the builder and constructs a [`TokenSnapshotBaseCapability`].
    /// This method will fail if any of the following fields are not set:
    /// - [`disabled`](TokenSnapshotBaseCapabilityBuilder::disabled)
    /// - [`displayable`](TokenSnapshotBaseCapabilityBuilder::displayable)
    /// - [`executable`](TokenSnapshotBaseCapabilityBuilder::executable)
    /// - [`observed`](TokenSnapshotBaseCapabilityBuilder::observed)
    /// - [`quotable`](TokenSnapshotBaseCapabilityBuilder::quotable)
    /// - [`reason`](TokenSnapshotBaseCapabilityBuilder::reason)
    /// - [`simulatable`](TokenSnapshotBaseCapabilityBuilder::simulatable)
    pub fn build(self) -> Result<TokenSnapshotBaseCapability, BuildError> {
        Ok(TokenSnapshotBaseCapability {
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
