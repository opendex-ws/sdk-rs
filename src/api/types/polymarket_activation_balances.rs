pub use crate::prelude::*;

/// Wallet balances in atomic units (pUSD has 6 decimals).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PolymarketActivationBalances {
    /// pUSD collateral that the CLOB reports.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clob_pusd_atomic: Option<String>,
    /// Always `"0"`.
    pub pol_wei: String,
    /// pUSD in the wallet at the finalized block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pusd_atomic: Option<String>,
    /// Always `"0"`.
    pub usdce_atomic: String,
}

impl PolymarketActivationBalances {
    pub fn builder() -> PolymarketActivationBalancesBuilder {
        <PolymarketActivationBalancesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketActivationBalancesBuilder {
    clob_pusd_atomic: Option<String>,
    pol_wei: Option<String>,
    pusd_atomic: Option<String>,
    usdce_atomic: Option<String>,
}

impl PolymarketActivationBalancesBuilder {
    pub fn clob_pusd_atomic(mut self, value: impl Into<String>) -> Self {
        self.clob_pusd_atomic = Some(value.into());
        self
    }

    pub fn pol_wei(mut self, value: impl Into<String>) -> Self {
        self.pol_wei = Some(value.into());
        self
    }

    pub fn pusd_atomic(mut self, value: impl Into<String>) -> Self {
        self.pusd_atomic = Some(value.into());
        self
    }

    pub fn usdce_atomic(mut self, value: impl Into<String>) -> Self {
        self.usdce_atomic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PolymarketActivationBalances`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pol_wei`](PolymarketActivationBalancesBuilder::pol_wei)
    /// - [`usdce_atomic`](PolymarketActivationBalancesBuilder::usdce_atomic)
    pub fn build(self) -> Result<PolymarketActivationBalances, BuildError> {
        Ok(PolymarketActivationBalances {
            clob_pusd_atomic: self.clob_pusd_atomic,
            pol_wei: self
                .pol_wei
                .ok_or_else(|| BuildError::missing_field("pol_wei"))?,
            pusd_atomic: self.pusd_atomic,
            usdce_atomic: self
                .usdce_atomic
                .ok_or_else(|| BuildError::missing_field("usdce_atomic"))?,
        })
    }
}
