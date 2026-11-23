pub use crate::prelude::*;

/// Outcome of one bounded user recovery.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FundingRecovery {
    pub accepted: bool,
    pub remaining: i64,
    #[serde(rename = "retryAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_at: Option<String>,
    pub state: String,
    pub terminal: bool,
    pub venue: String,
}

impl FundingRecovery {
    pub fn builder() -> FundingRecoveryBuilder {
        <FundingRecoveryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FundingRecoveryBuilder {
    accepted: Option<bool>,
    remaining: Option<i64>,
    retry_at: Option<String>,
    state: Option<String>,
    terminal: Option<bool>,
    venue: Option<String>,
}

impl FundingRecoveryBuilder {
    pub fn accepted(mut self, value: bool) -> Self {
        self.accepted = Some(value);
        self
    }

    pub fn remaining(mut self, value: i64) -> Self {
        self.remaining = Some(value);
        self
    }

    pub fn retry_at(mut self, value: impl Into<String>) -> Self {
        self.retry_at = Some(value.into());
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

    /// Consumes the builder and constructs a [`FundingRecovery`].
    /// This method will fail if any of the following fields are not set:
    /// - [`accepted`](FundingRecoveryBuilder::accepted)
    /// - [`remaining`](FundingRecoveryBuilder::remaining)
    /// - [`state`](FundingRecoveryBuilder::state)
    /// - [`terminal`](FundingRecoveryBuilder::terminal)
    /// - [`venue`](FundingRecoveryBuilder::venue)
    pub fn build(self) -> Result<FundingRecovery, BuildError> {
        Ok(FundingRecovery {
            accepted: self
                .accepted
                .ok_or_else(|| BuildError::missing_field("accepted"))?,
            remaining: self
                .remaining
                .ok_or_else(|| BuildError::missing_field("remaining"))?,
            retry_at: self.retry_at,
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
