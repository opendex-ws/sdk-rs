pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PnlUnattributedSeries {
    #[serde(rename = "dexProtocol")]
    pub dex_protocol: PnlSeries,
    pub launchpad: PnlSeries,
}

impl PnlUnattributedSeries {
    pub fn builder() -> PnlUnattributedSeriesBuilder {
        <PnlUnattributedSeriesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PnlUnattributedSeriesBuilder {
    dex_protocol: Option<PnlSeries>,
    launchpad: Option<PnlSeries>,
}

impl PnlUnattributedSeriesBuilder {
    pub fn dex_protocol(mut self, value: PnlSeries) -> Self {
        self.dex_protocol = Some(value);
        self
    }

    pub fn launchpad(mut self, value: PnlSeries) -> Self {
        self.launchpad = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PnlUnattributedSeries`].
    /// This method will fail if any of the following fields are not set:
    /// - [`dex_protocol`](PnlUnattributedSeriesBuilder::dex_protocol)
    /// - [`launchpad`](PnlUnattributedSeriesBuilder::launchpad)
    pub fn build(self) -> Result<PnlUnattributedSeries, BuildError> {
        Ok(PnlUnattributedSeries {
            dex_protocol: self
                .dex_protocol
                .ok_or_else(|| BuildError::missing_field("dex_protocol"))?,
            launchpad: self
                .launchpad
                .ok_or_else(|| BuildError::missing_field("launchpad"))?,
        })
    }
}
