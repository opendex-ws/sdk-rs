pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AddressPnl {
    #[serde(flatten)]
    pub pnl_metrics_fields: PnlMetrics,
    pub address: String,
    pub chain: Chain,
}

impl AddressPnl {
    pub fn builder() -> AddressPnlBuilder {
        <AddressPnlBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddressPnlBuilder {
    pnl_metrics_fields: Option<PnlMetrics>,
    address: Option<String>,
    chain: Option<Chain>,
}

impl AddressPnlBuilder {
    pub fn pnl_metrics_fields(mut self, value: PnlMetrics) -> Self {
        self.pnl_metrics_fields = Some(value);
        self
    }

    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AddressPnl`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pnl_metrics_fields`](AddressPnlBuilder::pnl_metrics_fields)
    /// - [`address`](AddressPnlBuilder::address)
    /// - [`chain`](AddressPnlBuilder::chain)
    pub fn build(self) -> Result<AddressPnl, BuildError> {
        Ok(AddressPnl {
            pnl_metrics_fields: self
                .pnl_metrics_fields
                .ok_or_else(|| BuildError::missing_field("pnl_metrics_fields"))?,
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
        })
    }
}
