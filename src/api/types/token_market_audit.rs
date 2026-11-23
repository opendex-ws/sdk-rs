pub use crate::prelude::*;

/// Token contract, trading-risk, promotion, and liquidity audit indicators. Percentage fields use public percent units: 50 means 50%, not 0.5. They reject negative values and are not capped at 100%. Missing audit inputs may be reported as `false` or 0, with no separate availability indicator.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenMarketAudit {
    /// Whether the token's source code is verified. Applies mainly to EVM contracts, where `false` only means no verification was reported.
    #[serde(rename = "contractVerified")]
    pub contract_verified: bool,
    /// Whether DexScreener reports a paid status for the token.
    #[serde(rename = "dexScreenerPaid")]
    pub dex_screener_paid: bool,
    /// Whether the token’s freeze authority remains active and can freeze accounts.
    pub freezable: bool,
    /// Whether selling the token is blocked. False when no honeypot data is available.
    pub honeypot: bool,
    /// Token-2022 transfer hook. `NONE`: no hook. `SAFE`: reviewed, a holder
    /// can always sell into the pool. `UNSAFE`: reviewed, can block sells
    /// (likely honeypot). `UNKNOWN`: not reviewed.
    pub hook: TokenMarketAuditHook,
    /// The hook program, when the token has one.
    #[serde(rename = "hookAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hook_address: Option<String>,
    /// Whether any of the pair's LP tokens are burned.
    #[serde(rename = "lpBurned")]
    pub lp_burned: bool,
    /// Whether the pair's liquidity is safely locked, meaning at least 90% is locked or burned. Bonding-curve pairs are always safe.
    #[serde(rename = "lpLockSafe")]
    pub lp_lock_safe: bool,
    /// Whether any of the pair's liquidity is locked or burned. See `lpLockedPct` for how much, and `lpLockSafe` for whether it clears the safety threshold.
    #[serde(rename = "lpLocked")]
    pub lp_locked: bool,
    /// Percentage of the pair's liquidity that is locked or burned. Unavailable data reports 0.
    #[serde(rename = "lpLockedPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub lp_locked_pct: f64,
    /// Largest share of total supply allowed in one transaction. A value of 0 can also mean the limit is unknown.
    #[serde(rename = "maxTxPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub max_tx_pct: f64,
    /// Largest share of total supply one wallet may hold. A value of 0 can also mean the limit is unknown.
    #[serde(rename = "maxWalletPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub max_wallet_pct: f64,
    /// Whether more supply can still be minted.
    pub mintable: bool,
    /// Whether token ownership is renounced, including ownership held by a burn address.
    pub renounced: bool,
    /// Percentage of total supply that is burned. Unavailable data reports 0.
    #[serde(rename = "supplyBurntPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub supply_burnt_pct: f64,
    /// Tax charged on buys. Unavailable data reports 0.
    #[serde(rename = "taxBuy")]
    #[serde(with = "crate::core::number_serializers")]
    pub tax_buy: f64,
    /// Tax charged on sells. Unavailable data reports 0.
    #[serde(rename = "taxSell")]
    #[serde(with = "crate::core::number_serializers")]
    pub tax_sell: f64,
    /// Tax charged on transfers between wallets. Unavailable data reports 0.
    #[serde(rename = "taxTransfer")]
    #[serde(with = "crate::core::number_serializers")]
    pub tax_transfer: f64,
    /// Whether the token uses an upgradeable proxy contract.
    pub upgradeable: bool,
}

impl TokenMarketAudit {
    pub fn builder() -> TokenMarketAuditBuilder {
        <TokenMarketAuditBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketAuditBuilder {
    contract_verified: Option<bool>,
    dex_screener_paid: Option<bool>,
    freezable: Option<bool>,
    honeypot: Option<bool>,
    hook: Option<TokenMarketAuditHook>,
    hook_address: Option<String>,
    lp_burned: Option<bool>,
    lp_lock_safe: Option<bool>,
    lp_locked: Option<bool>,
    lp_locked_pct: Option<f64>,
    max_tx_pct: Option<f64>,
    max_wallet_pct: Option<f64>,
    mintable: Option<bool>,
    renounced: Option<bool>,
    supply_burnt_pct: Option<f64>,
    tax_buy: Option<f64>,
    tax_sell: Option<f64>,
    tax_transfer: Option<f64>,
    upgradeable: Option<bool>,
}

impl TokenMarketAuditBuilder {
    pub fn contract_verified(mut self, value: bool) -> Self {
        self.contract_verified = Some(value);
        self
    }

    pub fn dex_screener_paid(mut self, value: bool) -> Self {
        self.dex_screener_paid = Some(value);
        self
    }

    pub fn freezable(mut self, value: bool) -> Self {
        self.freezable = Some(value);
        self
    }

    pub fn honeypot(mut self, value: bool) -> Self {
        self.honeypot = Some(value);
        self
    }

    pub fn hook(mut self, value: TokenMarketAuditHook) -> Self {
        self.hook = Some(value);
        self
    }

    pub fn hook_address(mut self, value: impl Into<String>) -> Self {
        self.hook_address = Some(value.into());
        self
    }

    pub fn lp_burned(mut self, value: bool) -> Self {
        self.lp_burned = Some(value);
        self
    }

    pub fn lp_lock_safe(mut self, value: bool) -> Self {
        self.lp_lock_safe = Some(value);
        self
    }

    pub fn lp_locked(mut self, value: bool) -> Self {
        self.lp_locked = Some(value);
        self
    }

    pub fn lp_locked_pct(mut self, value: f64) -> Self {
        self.lp_locked_pct = Some(value);
        self
    }

    pub fn max_tx_pct(mut self, value: f64) -> Self {
        self.max_tx_pct = Some(value);
        self
    }

    pub fn max_wallet_pct(mut self, value: f64) -> Self {
        self.max_wallet_pct = Some(value);
        self
    }

    pub fn mintable(mut self, value: bool) -> Self {
        self.mintable = Some(value);
        self
    }

    pub fn renounced(mut self, value: bool) -> Self {
        self.renounced = Some(value);
        self
    }

    pub fn supply_burnt_pct(mut self, value: f64) -> Self {
        self.supply_burnt_pct = Some(value);
        self
    }

    pub fn tax_buy(mut self, value: f64) -> Self {
        self.tax_buy = Some(value);
        self
    }

    pub fn tax_sell(mut self, value: f64) -> Self {
        self.tax_sell = Some(value);
        self
    }

    pub fn tax_transfer(mut self, value: f64) -> Self {
        self.tax_transfer = Some(value);
        self
    }

    pub fn upgradeable(mut self, value: bool) -> Self {
        self.upgradeable = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketAudit`].
    /// This method will fail if any of the following fields are not set:
    /// - [`contract_verified`](TokenMarketAuditBuilder::contract_verified)
    /// - [`dex_screener_paid`](TokenMarketAuditBuilder::dex_screener_paid)
    /// - [`freezable`](TokenMarketAuditBuilder::freezable)
    /// - [`honeypot`](TokenMarketAuditBuilder::honeypot)
    /// - [`hook`](TokenMarketAuditBuilder::hook)
    /// - [`lp_burned`](TokenMarketAuditBuilder::lp_burned)
    /// - [`lp_lock_safe`](TokenMarketAuditBuilder::lp_lock_safe)
    /// - [`lp_locked`](TokenMarketAuditBuilder::lp_locked)
    /// - [`lp_locked_pct`](TokenMarketAuditBuilder::lp_locked_pct)
    /// - [`max_tx_pct`](TokenMarketAuditBuilder::max_tx_pct)
    /// - [`max_wallet_pct`](TokenMarketAuditBuilder::max_wallet_pct)
    /// - [`mintable`](TokenMarketAuditBuilder::mintable)
    /// - [`renounced`](TokenMarketAuditBuilder::renounced)
    /// - [`supply_burnt_pct`](TokenMarketAuditBuilder::supply_burnt_pct)
    /// - [`tax_buy`](TokenMarketAuditBuilder::tax_buy)
    /// - [`tax_sell`](TokenMarketAuditBuilder::tax_sell)
    /// - [`tax_transfer`](TokenMarketAuditBuilder::tax_transfer)
    /// - [`upgradeable`](TokenMarketAuditBuilder::upgradeable)
    pub fn build(self) -> Result<TokenMarketAudit, BuildError> {
        Ok(TokenMarketAudit {
            contract_verified: self
                .contract_verified
                .ok_or_else(|| BuildError::missing_field("contract_verified"))?,
            dex_screener_paid: self
                .dex_screener_paid
                .ok_or_else(|| BuildError::missing_field("dex_screener_paid"))?,
            freezable: self
                .freezable
                .ok_or_else(|| BuildError::missing_field("freezable"))?,
            honeypot: self
                .honeypot
                .ok_or_else(|| BuildError::missing_field("honeypot"))?,
            hook: self.hook.ok_or_else(|| BuildError::missing_field("hook"))?,
            hook_address: self.hook_address,
            lp_burned: self
                .lp_burned
                .ok_or_else(|| BuildError::missing_field("lp_burned"))?,
            lp_lock_safe: self
                .lp_lock_safe
                .ok_or_else(|| BuildError::missing_field("lp_lock_safe"))?,
            lp_locked: self
                .lp_locked
                .ok_or_else(|| BuildError::missing_field("lp_locked"))?,
            lp_locked_pct: self
                .lp_locked_pct
                .ok_or_else(|| BuildError::missing_field("lp_locked_pct"))?,
            max_tx_pct: self
                .max_tx_pct
                .ok_or_else(|| BuildError::missing_field("max_tx_pct"))?,
            max_wallet_pct: self
                .max_wallet_pct
                .ok_or_else(|| BuildError::missing_field("max_wallet_pct"))?,
            mintable: self
                .mintable
                .ok_or_else(|| BuildError::missing_field("mintable"))?,
            renounced: self
                .renounced
                .ok_or_else(|| BuildError::missing_field("renounced"))?,
            supply_burnt_pct: self
                .supply_burnt_pct
                .ok_or_else(|| BuildError::missing_field("supply_burnt_pct"))?,
            tax_buy: self
                .tax_buy
                .ok_or_else(|| BuildError::missing_field("tax_buy"))?,
            tax_sell: self
                .tax_sell
                .ok_or_else(|| BuildError::missing_field("tax_sell"))?,
            tax_transfer: self
                .tax_transfer
                .ok_or_else(|| BuildError::missing_field("tax_transfer"))?,
            upgradeable: self
                .upgradeable
                .ok_or_else(|| BuildError::missing_field("upgradeable"))?,
        })
    }
}
