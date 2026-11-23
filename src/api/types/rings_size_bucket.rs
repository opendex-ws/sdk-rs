pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsSizeBucket {
    pub deposits: i64,
    pub label: String,
    pub withdrawals: i64,
}

impl RingsSizeBucket {
    pub fn builder() -> RingsSizeBucketBuilder {
        <RingsSizeBucketBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsSizeBucketBuilder {
    deposits: Option<i64>,
    label: Option<String>,
    withdrawals: Option<i64>,
}

impl RingsSizeBucketBuilder {
    pub fn deposits(mut self, value: i64) -> Self {
        self.deposits = Some(value);
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn withdrawals(mut self, value: i64) -> Self {
        self.withdrawals = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsSizeBucket`].
    /// This method will fail if any of the following fields are not set:
    /// - [`deposits`](RingsSizeBucketBuilder::deposits)
    /// - [`label`](RingsSizeBucketBuilder::label)
    /// - [`withdrawals`](RingsSizeBucketBuilder::withdrawals)
    pub fn build(self) -> Result<RingsSizeBucket, BuildError> {
        Ok(RingsSizeBucket {
            deposits: self
                .deposits
                .ok_or_else(|| BuildError::missing_field("deposits"))?,
            label: self
                .label
                .ok_or_else(|| BuildError::missing_field("label"))?,
            withdrawals: self
                .withdrawals
                .ok_or_else(|| BuildError::missing_field("withdrawals"))?,
        })
    }
}
