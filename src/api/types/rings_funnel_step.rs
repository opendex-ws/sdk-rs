pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RingsFunnelStep {
    pub count: i64,
    pub key: RingsFunnelStepKey,
}

impl RingsFunnelStep {
    pub fn builder() -> RingsFunnelStepBuilder {
        <RingsFunnelStepBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsFunnelStepBuilder {
    count: Option<i64>,
    key: Option<RingsFunnelStepKey>,
}

impl RingsFunnelStepBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn key(mut self, value: RingsFunnelStepKey) -> Self {
        self.key = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsFunnelStep`].
    /// This method will fail if any of the following fields are not set:
    /// - [`count`](RingsFunnelStepBuilder::count)
    /// - [`key`](RingsFunnelStepBuilder::key)
    pub fn build(self) -> Result<RingsFunnelStep, BuildError> {
        Ok(RingsFunnelStep {
            count: self
                .count
                .ok_or_else(|| BuildError::missing_field("count"))?,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
        })
    }
}
