pub use crate::prelude::*;

/// Typed state machine view for one venue. A pure read: no row is created and
/// no wallet is woken.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FundingMachine {
    pub active: bool,
    pub enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<FundingMachineError>,
    #[serde(rename = "nextAttemptAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_attempt_at: Option<String>,
    /// False until the first user activity creates the wallet row.
    pub provisioned: bool,
    /// Why the user is not eligible, when the state is `ineligible`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    pub recovery: FundingRecoveryWindow,
    pub state: String,
    pub terminal: bool,
    pub venue: String,
}

impl FundingMachine {
    pub fn builder() -> FundingMachineBuilder {
        <FundingMachineBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FundingMachineBuilder {
    active: Option<bool>,
    enabled: Option<bool>,
    error: Option<FundingMachineError>,
    next_attempt_at: Option<String>,
    provisioned: Option<bool>,
    reason: Option<String>,
    recovery: Option<FundingRecoveryWindow>,
    state: Option<String>,
    terminal: Option<bool>,
    venue: Option<String>,
}

impl FundingMachineBuilder {
    pub fn active(mut self, value: bool) -> Self {
        self.active = Some(value);
        self
    }

    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn error(mut self, value: FundingMachineError) -> Self {
        self.error = Some(value);
        self
    }

    pub fn next_attempt_at(mut self, value: impl Into<String>) -> Self {
        self.next_attempt_at = Some(value.into());
        self
    }

    pub fn provisioned(mut self, value: bool) -> Self {
        self.provisioned = Some(value);
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    pub fn recovery(mut self, value: FundingRecoveryWindow) -> Self {
        self.recovery = Some(value);
        self
    }

    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }

    pub fn terminal(mut self, value: bool) -> Self {
        self.terminal = Some(value);
        self
    }

    pub fn venue(mut self, value: impl Into<String>) -> Self {
        self.venue = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`FundingMachine`].
    /// This method will fail if any of the following fields are not set:
    /// - [`active`](FundingMachineBuilder::active)
    /// - [`enabled`](FundingMachineBuilder::enabled)
    /// - [`provisioned`](FundingMachineBuilder::provisioned)
    /// - [`recovery`](FundingMachineBuilder::recovery)
    /// - [`state`](FundingMachineBuilder::state)
    /// - [`terminal`](FundingMachineBuilder::terminal)
    /// - [`venue`](FundingMachineBuilder::venue)
    pub fn build(self) -> Result<FundingMachine, BuildError> {
        Ok(FundingMachine {
            active: self
                .active
                .ok_or_else(|| BuildError::missing_field("active"))?,
            enabled: self
                .enabled
                .ok_or_else(|| BuildError::missing_field("enabled"))?,
            error: self.error,
            next_attempt_at: self.next_attempt_at,
            provisioned: self
                .provisioned
                .ok_or_else(|| BuildError::missing_field("provisioned"))?,
            reason: self.reason,
            recovery: self
                .recovery
                .ok_or_else(|| BuildError::missing_field("recovery"))?,
            state: self
                .state
                .ok_or_else(|| BuildError::missing_field("state"))?,
            terminal: self
                .terminal
                .ok_or_else(|| BuildError::missing_field("terminal"))?,
            venue: self
                .venue
                .ok_or_else(|| BuildError::missing_field("venue"))?,
        })
    }
}
