pub use crate::prelude::*;

/// Exchange approvals of the wallet.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PolymarketActivationAllowances {
    pub buy_approved: bool,
    /// pUSD allowance for the exchange, in atomic units. Null when the setup came from stored proof.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_atomic: Option<String>,
    /// Always `"0"`.
    pub onramp_atomic: String,
    pub sell_approved: bool,
}

impl PolymarketActivationAllowances {
    pub fn builder() -> PolymarketActivationAllowancesBuilder {
        <PolymarketActivationAllowancesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketActivationAllowancesBuilder {
    buy_approved: Option<bool>,
    buy_atomic: Option<String>,
    onramp_atomic: Option<String>,
    sell_approved: Option<bool>,
}

impl PolymarketActivationAllowancesBuilder {
    pub fn buy_approved(mut self, value: bool) -> Self {
        self.buy_approved = Some(value);
        self
    }

    pub fn buy_atomic(mut self, value: impl Into<String>) -> Self {
        self.buy_atomic = Some(value.into());
        self
    }

    pub fn onramp_atomic(mut self, value: impl Into<String>) -> Self {
        self.onramp_atomic = Some(value.into());
        self
    }

    pub fn sell_approved(mut self, value: bool) -> Self {
        self.sell_approved = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PolymarketActivationAllowances`].
    /// This method will fail if any of the following fields are not set:
    /// - [`buy_approved`](PolymarketActivationAllowancesBuilder::buy_approved)
    /// - [`onramp_atomic`](PolymarketActivationAllowancesBuilder::onramp_atomic)
    /// - [`sell_approved`](PolymarketActivationAllowancesBuilder::sell_approved)
    pub fn build(self) -> Result<PolymarketActivationAllowances, BuildError> {
        Ok(PolymarketActivationAllowances {
            buy_approved: self
                .buy_approved
                .ok_or_else(|| BuildError::missing_field("buy_approved"))?,
            buy_atomic: self.buy_atomic,
            onramp_atomic: self
                .onramp_atomic
                .ok_or_else(|| BuildError::missing_field("onramp_atomic"))?,
            sell_approved: self
                .sell_approved
                .ok_or_else(|| BuildError::missing_field("sell_approved"))?,
        })
    }
}
