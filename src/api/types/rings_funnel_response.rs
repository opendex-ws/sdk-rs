pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsFunnelResponse {
    pub steps: Vec<RingsFunnelStep>,
}

impl RingsFunnelResponse {
    pub fn builder() -> RingsFunnelResponseBuilder {
        <RingsFunnelResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsFunnelResponseBuilder {
    steps: Option<Vec<RingsFunnelStep>>,
}

impl RingsFunnelResponseBuilder {
    pub fn steps(mut self, value: Vec<RingsFunnelStep>) -> Self {
        self.steps = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsFunnelResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`steps`](RingsFunnelResponseBuilder::steps)
    pub fn build(self) -> Result<RingsFunnelResponse, BuildError> {
        Ok(RingsFunnelResponse {
            steps: self
                .steps
                .ok_or_else(|| BuildError::missing_field("steps"))?,
        })
    }
}
