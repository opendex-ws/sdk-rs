pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DexProtocolPnlSeries {
    pub chain: Chain,
    #[serde(rename = "platformType")]
    pub platform_type: PlatformType,
    pub series: PnlSeries,
}

impl DexProtocolPnlSeries {
    pub fn builder() -> DexProtocolPnlSeriesBuilder {
        <DexProtocolPnlSeriesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DexProtocolPnlSeriesBuilder {
    chain: Option<Chain>,
    platform_type: Option<PlatformType>,
    series: Option<PnlSeries>,
}

impl DexProtocolPnlSeriesBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn platform_type(mut self, value: PlatformType) -> Self {
        self.platform_type = Some(value);
        self
    }

    pub fn series(mut self, value: PnlSeries) -> Self {
        self.series = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DexProtocolPnlSeries`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](DexProtocolPnlSeriesBuilder::chain)
    /// - [`platform_type`](DexProtocolPnlSeriesBuilder::platform_type)
    /// - [`series`](DexProtocolPnlSeriesBuilder::series)
    pub fn build(self) -> Result<DexProtocolPnlSeries, BuildError> {
        Ok(DexProtocolPnlSeries {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            platform_type: self
                .platform_type
                .ok_or_else(|| BuildError::missing_field("platform_type"))?,
            series: self
                .series
                .ok_or_else(|| BuildError::missing_field("series"))?,
        })
    }
}
