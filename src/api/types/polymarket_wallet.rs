pub use crate::prelude::*;

/// Deposit wallet and trading setup.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PolymarketWallet {
    pub activation_state: PolymarketActivationState,
    /// `buy_approved` and `sell_approved` are both `true`.
    pub approved: bool,
    /// Setup cannot continue until the wallet is deployed or recovered.
    pub blocked: bool,
    /// Every exchange (CTF, neg-risk CTF, and ExchangeV3) and the NegRiskAdapter may spend the wallet's pUSD.
    pub buy_approved: bool,
    /// The deposit wallet contract exists at the finalized block.
    pub deployed: bool,
    /// Same as `wallet`.
    pub deposit_wallet: String,
    /// Wallet deployment failed.
    pub failed: bool,
    /// Same as `wallet`. The CLOB funder address for orders.
    pub funder: String,
    /// Older wallet of this user, if one exists.
    #[serde(rename = "legacyWallet")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legacy_wallet: Option<String>,
    /// Always `true`.
    pub live_money_enabled: bool,
    pub org_id: String,
    /// Same as `activation_state`.
    pub phase: PolymarketActivationState,
    /// Every exchange may move the wallet's outcome tokens (CTF tokens, and PositionManager positions for ExchangeV3).
    pub sell_approved: bool,
    /// The wallet is deployed, not blocked, and approved for buys and sells.
    pub trading_ready: bool,
    pub user_id: String,
    /// Deposit wallet on Polygon (EIP-55). It holds the pUSD collateral and outcome tokens.
    pub wallet: String,
}

impl PolymarketWallet {
    pub fn builder() -> PolymarketWalletBuilder {
        <PolymarketWalletBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketWalletBuilder {
    activation_state: Option<PolymarketActivationState>,
    approved: Option<bool>,
    blocked: Option<bool>,
    buy_approved: Option<bool>,
    deployed: Option<bool>,
    deposit_wallet: Option<String>,
    failed: Option<bool>,
    funder: Option<String>,
    legacy_wallet: Option<String>,
    live_money_enabled: Option<bool>,
    org_id: Option<String>,
    phase: Option<PolymarketActivationState>,
    sell_approved: Option<bool>,
    trading_ready: Option<bool>,
    user_id: Option<String>,
    wallet: Option<String>,
}

impl PolymarketWalletBuilder {
    pub fn activation_state(mut self, value: PolymarketActivationState) -> Self {
        self.activation_state = Some(value);
        self
    }

    pub fn approved(mut self, value: bool) -> Self {
        self.approved = Some(value);
        self
    }

    pub fn blocked(mut self, value: bool) -> Self {
        self.blocked = Some(value);
        self
    }

    pub fn buy_approved(mut self, value: bool) -> Self {
        self.buy_approved = Some(value);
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

    pub fn live_money_enabled(mut self, value: bool) -> Self {
        self.live_money_enabled = Some(value);
        self
    }

    pub fn org_id(mut self, value: impl Into<String>) -> Self {
        self.org_id = Some(value.into());
        self
    }

    pub fn phase(mut self, value: PolymarketActivationState) -> Self {
        self.phase = Some(value);
        self
    }

    pub fn sell_approved(mut self, value: bool) -> Self {
        self.sell_approved = Some(value);
        self
    }

    pub fn trading_ready(mut self, value: bool) -> Self {
        self.trading_ready = Some(value);
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn wallet(mut self, value: impl Into<String>) -> Self {
        self.wallet = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PolymarketWallet`].
    /// This method will fail if any of the following fields are not set:
    /// - [`activation_state`](PolymarketWalletBuilder::activation_state)
    /// - [`approved`](PolymarketWalletBuilder::approved)
    /// - [`blocked`](PolymarketWalletBuilder::blocked)
    /// - [`buy_approved`](PolymarketWalletBuilder::buy_approved)
    /// - [`deployed`](PolymarketWalletBuilder::deployed)
    /// - [`deposit_wallet`](PolymarketWalletBuilder::deposit_wallet)
    /// - [`failed`](PolymarketWalletBuilder::failed)
    /// - [`funder`](PolymarketWalletBuilder::funder)
    /// - [`live_money_enabled`](PolymarketWalletBuilder::live_money_enabled)
    /// - [`org_id`](PolymarketWalletBuilder::org_id)
    /// - [`phase`](PolymarketWalletBuilder::phase)
    /// - [`sell_approved`](PolymarketWalletBuilder::sell_approved)
    /// - [`trading_ready`](PolymarketWalletBuilder::trading_ready)
    /// - [`user_id`](PolymarketWalletBuilder::user_id)
    /// - [`wallet`](PolymarketWalletBuilder::wallet)
    pub fn build(self) -> Result<PolymarketWallet, BuildError> {
        Ok(PolymarketWallet {
            activation_state: self
                .activation_state
                .ok_or_else(|| BuildError::missing_field("activation_state"))?,
            approved: self
                .approved
                .ok_or_else(|| BuildError::missing_field("approved"))?,
            blocked: self
                .blocked
                .ok_or_else(|| BuildError::missing_field("blocked"))?,
            buy_approved: self
                .buy_approved
                .ok_or_else(|| BuildError::missing_field("buy_approved"))?,
            deployed: self
                .deployed
                .ok_or_else(|| BuildError::missing_field("deployed"))?,
            deposit_wallet: self
                .deposit_wallet
                .ok_or_else(|| BuildError::missing_field("deposit_wallet"))?,
            failed: self
                .failed
                .ok_or_else(|| BuildError::missing_field("failed"))?,
            funder: self
                .funder
                .ok_or_else(|| BuildError::missing_field("funder"))?,
            legacy_wallet: self.legacy_wallet,
            live_money_enabled: self
                .live_money_enabled
                .ok_or_else(|| BuildError::missing_field("live_money_enabled"))?,
            org_id: self
                .org_id
                .ok_or_else(|| BuildError::missing_field("org_id"))?,
            phase: self
                .phase
                .ok_or_else(|| BuildError::missing_field("phase"))?,
            sell_approved: self
                .sell_approved
                .ok_or_else(|| BuildError::missing_field("sell_approved"))?,
            trading_ready: self
                .trading_ready
                .ok_or_else(|| BuildError::missing_field("trading_ready"))?,
            user_id: self
                .user_id
                .ok_or_else(|| BuildError::missing_field("user_id"))?,
            wallet: self
                .wallet
                .ok_or_else(|| BuildError::missing_field("wallet"))?,
        })
    }
}
