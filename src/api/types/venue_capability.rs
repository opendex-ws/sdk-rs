pub use crate::prelude::*;

/// Independent catalog support flags and a reason. Display provenance and pool review do not authorize execution. A successful quote does not replace full-route simulation or enforcement of requested fee and output limits.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct VenueCapability {
    pub disabled: bool,
    pub displayable: bool,
    pub executable: bool,
    pub observed: bool,
    pub quotable: bool,
    pub reason: String,
    pub simulatable: bool,
}

impl VenueCapability {
    pub fn builder() -> VenueCapabilityBuilder {
        <VenueCapabilityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VenueCapabilityBuilder {
    disabled: Option<bool>,
    displayable: Option<bool>,
    executable: Option<bool>,
    observed: Option<bool>,
    quotable: Option<bool>,
    reason: Option<String>,
    simulatable: Option<bool>,
}

impl VenueCapabilityBuilder {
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

    /// Consumes the builder and constructs a [`VenueCapability`].
    /// This method will fail if any of the following fields are not set:
    /// - [`disabled`](VenueCapabilityBuilder::disabled)
    /// - [`displayable`](VenueCapabilityBuilder::displayable)
    /// - [`executable`](VenueCapabilityBuilder::executable)
    /// - [`observed`](VenueCapabilityBuilder::observed)
    /// - [`quotable`](VenueCapabilityBuilder::quotable)
    /// - [`reason`](VenueCapabilityBuilder::reason)
    /// - [`simulatable`](VenueCapabilityBuilder::simulatable)
    pub fn build(self) -> Result<VenueCapability, BuildError> {
        Ok(VenueCapability {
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
