pub use crate::prelude::*;

/// Setup for one exchange.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PolymarketActivation {
    pub allowances: PolymarketActivationAllowances,
    pub balances: PolymarketActivationBalances,
    pub blocked: bool,
    pub deployed: bool,
    pub deposit_wallet: String,
    /// Exchange contract for the requested profile.
    pub exchange: String,
    pub failed: bool,
    pub funder: String,
    #[serde(rename = "legacyWallet")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legacy_wallet: Option<String>,
    /// Same as `state`.
    pub phase: PolymarketActivationState,
    /// The wallet can trade on the requested exchange.
    pub ready: bool,
    pub state: PolymarketActivationState,
}

impl PolymarketActivation {
    pub fn builder() -> PolymarketActivationBuilder {
        <PolymarketActivationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketActivationBuilder {
    allowances: Option<PolymarketActivationAllowances>,
    balances: Option<PolymarketActivationBalances>,
    blocked: Option<bool>,
    deployed: Option<bool>,
    deposit_wallet: Option<String>,
    exchange: Option<String>,
    failed: Option<bool>,
    funder: Option<String>,
    legacy_wallet: Option<String>,
    phase: Option<PolymarketActivationState>,
    ready: Option<bool>,
    state: Option<PolymarketActivationState>,
}

impl PolymarketActivationBuilder {
    pub fn allowances(mut self, value: PolymarketActivationAllowances) -> Self {
        self.allowances = Some(value);
        self
    }

    pub fn balances(mut self, value: PolymarketActivationBalances) -> Self {
        self.balances = Some(value);
        self
    }

    pub fn blocked(mut self, value: bool) -> Self {
        self.blocked = Some(value);
        self
    }

    pub fn deployed(mut self, value: bool) -> Self {
        self.deployed = Some(value);
        self
    }

    pub fn deposit_wallet(mut self, value: impl Into<String>) -> Self {
        self.deposit_wallet = Some(value.into());
        self
    }

    pub fn exchange(mut self, value: impl Into<String>) -> Self {
        self.exchange = Some(value.into());
        self
    }

    pub fn failed(mut self, value: bool) -> Self {
        self.failed = Some(value);
        self
    }

    pub fn funder(mut self, value: impl Into<String>) -> Self {
        self.funder = Some(value.into());
        self
    }

    pub fn legacy_wallet(mut self, value: impl Into<String>) -> Self {
        self.legacy_wallet = Some(value.into());
        self
    }

    pub fn phase(mut self, value: PolymarketActivationState) -> Self {
        self.phase = Some(value);
        self
    }

    pub fn ready(mut self, value: bool) -> Self {
        self.ready = Some(value);
        self
    }

    pub fn state(mut self, value: PolymarketActivationState) -> Self {
        self.state = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PolymarketActivation`].
    /// This method will fail if any of the following fields are not set:
    /// - [`allowances`](PolymarketActivationBuilder::allowances)
    /// - [`balances`](PolymarketActivationBuilder::balances)
    /// - [`blocked`](PolymarketActivationBuilder::blocked)
    /// - [`deployed`](PolymarketActivationBuilder::deployed)
    /// - [`deposit_wallet`](PolymarketActivationBuilder::deposit_wallet)
    /// - [`exchange`](PolymarketActivationBuilder::exchange)
    /// - [`failed`](PolymarketActivationBuilder::failed)
    /// - [`funder`](PolymarketActivationBuilder::funder)
    /// - [`phase`](PolymarketActivationBuilder::phase)
    /// - [`ready`](PolymarketActivationBuilder::ready)
    /// - [`state`](PolymarketActivationBuilder::state)
    pub fn build(self) -> Result<PolymarketActivation, BuildError> {
        Ok(PolymarketActivation {
            allowances: self
                .allowances
                .ok_or_else(|| BuildError::missing_field("allowances"))?,
            balances: self
                .balances
                .ok_or_else(|| BuildError::missing_field("balances"))?,
            blocked: self
                .blocked
                .ok_or_else(|| BuildError::missing_field("blocked"))?,
            deployed: self
                .deployed
                .ok_or_else(|| BuildError::missing_field("deployed"))?,
            deposit_wallet: self
                .deposit_wallet
                .ok_or_else(|| BuildError::missing_field("deposit_wallet"))?,
            exchange: self
                .exchange
                .ok_or_else(|| BuildError::missing_field("exchange"))?,
            failed: self
                .failed
                .ok_or_else(|| BuildError::missing_field("failed"))?,
            funder: self
                .funder
                .ok_or_else(|| BuildError::missing_field("funder"))?,
            legacy_wallet: self.legacy_wallet,
            phase: self
                .phase
                .ok_or_else(|| BuildError::missing_field("phase"))?,
            ready: self
                .ready
                .ok_or_else(|| BuildError::missing_field("ready"))?,
            state: self
                .state
                .ok_or_else(|| BuildError::missing_field("state"))?,
        })
    }
}
