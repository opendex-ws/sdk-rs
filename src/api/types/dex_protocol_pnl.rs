pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DexProtocolPnl {
    #[serde(flatten)]
    pub pnl_metrics_fields: PnlMetrics,
    pub chain: Chain,
    #[serde(rename = "platformType")]
    pub platform_type: PlatformType,
}

impl DexProtocolPnl {
    pub fn builder() -> DexProtocolPnlBuilder {
        <DexProtocolPnlBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DexProtocolPnlBuilder {
    pnl_metrics_fields: Option<PnlMetrics>,
    chain: Option<Chain>,
    platform_type: Option<PlatformType>,
}

impl DexProtocolPnlBuilder {
    pub fn pnl_metrics_fields(mut self, value: PnlMetrics) -> Self {
        self.pnl_metrics_fields = Some(value);
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn platform_type(mut self, value: PlatformType) -> Self {
        self.platform_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DexProtocolPnl`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pnl_metrics_fields`](DexProtocolPnlBuilder::pnl_metrics_fields)
    /// - [`chain`](DexProtocolPnlBuilder::chain)
    /// - [`platform_type`](DexProtocolPnlBuilder::platform_type)
    pub fn build(self) -> Result<DexProtocolPnl, BuildError> {
        Ok(DexProtocolPnl {
            pnl_metrics_fields: self
                .pnl_metrics_fields
                .ok_or_else(|| BuildError::missing_field("pnl_metrics_fields"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            platform_type: self
                .platform_type
                .ok_or_else(|| BuildError::missing_field("platform_type"))?,
        })
    }
}
