pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct ClFactoryKeySlipstreamTickSpacing {
    pub slipstream_tick_spacing: i64,
}

impl ClFactoryKeySlipstreamTickSpacing {
    pub fn builder() -> ClFactoryKeySlipstreamTickSpacingBuilder {
        <ClFactoryKeySlipstreamTickSpacingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ClFactoryKeySlipstreamTickSpacingBuilder {
    slipstream_tick_spacing: Option<i64>,
}

impl ClFactoryKeySlipstreamTickSpacingBuilder {
    pub fn slipstream_tick_spacing(mut self, value: i64) -> Self {
        self.slipstream_tick_spacing = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ClFactoryKeySlipstreamTickSpacing`].
    /// This method will fail if any of the following fields are not set:
    /// - [`slipstream_tick_spacing`](ClFactoryKeySlipstreamTickSpacingBuilder::slipstream_tick_spacing)
    pub fn build(self) -> Result<ClFactoryKeySlipstreamTickSpacing, BuildError> {
        Ok(ClFactoryKeySlipstreamTickSpacing {
            slipstream_tick_spacing: self
                .slipstream_tick_spacing
                .ok_or_else(|| BuildError::missing_field("slipstream_tick_spacing"))?,
        })
    }
}
