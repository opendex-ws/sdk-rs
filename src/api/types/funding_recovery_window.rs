pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FundingRecoveryWindow {
    pub count: i64,
    #[serde(rename = "lastAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_at: Option<String>,
    #[serde(rename = "windowStartedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_started_at: Option<String>,
}

impl FundingRecoveryWindow {
    pub fn builder() -> FundingRecoveryWindowBuilder {
        <FundingRecoveryWindowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FundingRecoveryWindowBuilder {
    count: Option<i64>,
    last_at: Option<String>,
    window_started_at: Option<String>,
}

impl FundingRecoveryWindowBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn last_at(mut self, value: impl Into<String>) -> Self {
        self.last_at = Some(value.into());
        self
    }

    pub fn window_started_at(mut self, value: impl Into<String>) -> Self {
        self.window_started_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`FundingRecoveryWindow`].
    /// This method will fail if any of the following fields are not set:
    /// - [`count`](FundingRecoveryWindowBuilder::count)
    pub fn build(self) -> Result<FundingRecoveryWindow, BuildError> {
        Ok(FundingRecoveryWindow {
            count: self
                .count
                .ok_or_else(|| BuildError::missing_field("count"))?,
            last_at: self.last_at,
            window_started_at: self.window_started_at,
        })
    }
}
