pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChainPnl {
    #[serde(flatten)]
    pub pnl_metrics_fields: PnlMetrics,
    pub chain: Chain,
}

impl ChainPnl {
    pub fn builder() -> ChainPnlBuilder {
        <ChainPnlBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChainPnlBuilder {
    pnl_metrics_fields: Option<PnlMetrics>,
    chain: Option<Chain>,
}

impl ChainPnlBuilder {
    pub fn pnl_metrics_fields(mut self, value: PnlMetrics) -> Self {
        self.pnl_metrics_fields = Some(value);
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChainPnl`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pnl_metrics_fields`](ChainPnlBuilder::pnl_metrics_fields)
    /// - [`chain`](ChainPnlBuilder::chain)
    pub fn build(self) -> Result<ChainPnl, BuildError> {
        Ok(ChainPnl {
            pnl_metrics_fields: self
                .pnl_metrics_fields
                .ok_or_else(|| BuildError::missing_field("pnl_metrics_fields"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
        })
    }
}
