pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PnlUnattributed {
    #[serde(rename = "dexProtocol")]
    pub dex_protocol: PnlMetrics,
    pub launchpad: PnlMetrics,
}

impl PnlUnattributed {
    pub fn builder() -> PnlUnattributedBuilder {
        <PnlUnattributedBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PnlUnattributedBuilder {
    dex_protocol: Option<PnlMetrics>,
    launchpad: Option<PnlMetrics>,
}

impl PnlUnattributedBuilder {
    pub fn dex_protocol(mut self, value: PnlMetrics) -> Self {
        self.dex_protocol = Some(value);
        self
    }

    pub fn launchpad(mut self, value: PnlMetrics) -> Self {
        self.launchpad = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PnlUnattributed`].
    /// This method will fail if any of the following fields are not set:
    /// - [`dex_protocol`](PnlUnattributedBuilder::dex_protocol)
    /// - [`launchpad`](PnlUnattributedBuilder::launchpad)
    pub fn build(self) -> Result<PnlUnattributed, BuildError> {
        Ok(PnlUnattributed {
            dex_protocol: self
                .dex_protocol
                .ok_or_else(|| BuildError::missing_field("dex_protocol"))?,
            launchpad: self
                .launchpad
                .ok_or_else(|| BuildError::missing_field("launchpad"))?,
        })
    }
}
