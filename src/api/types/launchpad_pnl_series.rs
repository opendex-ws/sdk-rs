pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LaunchpadPnlSeries {
    pub chain: Chain,
    #[serde(rename = "platformType")]
    pub platform_type: PlatformType,
    pub series: PnlSeries,
}

impl LaunchpadPnlSeries {
    pub fn builder() -> LaunchpadPnlSeriesBuilder {
        <LaunchpadPnlSeriesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LaunchpadPnlSeriesBuilder {
    chain: Option<Chain>,
    platform_type: Option<PlatformType>,
    series: Option<PnlSeries>,
}

impl LaunchpadPnlSeriesBuilder {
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

    /// Consumes the builder and constructs a [`LaunchpadPnlSeries`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](LaunchpadPnlSeriesBuilder::chain)
    /// - [`platform_type`](LaunchpadPnlSeriesBuilder::platform_type)
    /// - [`series`](LaunchpadPnlSeriesBuilder::series)
    pub fn build(self) -> Result<LaunchpadPnlSeries, BuildError> {
        Ok(LaunchpadPnlSeries {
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
