pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SafetyResponse {
    #[serde(rename = "burnedSupplyPct")]
    #[serde(default)]
    pub burned_supply_pct: StringEncodedDecimal,
    #[serde(rename = "buyFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_fee: Option<StringEncodedDecimal>,
    #[serde(rename = "dexPaid")]
    #[serde(default)]
    pub dex_paid: bool,
    #[serde(default)]
    pub freezable: bool,
    #[serde(default)]
    pub honeypot: bool,
    #[serde(rename = "lpLocked")]
    #[serde(default)]
    pub lp_locked: bool,
    #[serde(rename = "lpLockedPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lp_locked_pct: Option<StringEncodedDecimal>,
    #[serde(rename = "maxTxPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tx_pct: Option<StringEncodedDecimal>,
    #[serde(rename = "maxWalletPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_wallet_pct: Option<StringEncodedDecimal>,
    #[serde(default)]
    pub mintable: bool,
    #[serde(default)]
    pub proxy: bool,
    #[serde(default)]
    pub renounced: bool,
    #[serde(rename = "sellFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_fee: Option<StringEncodedDecimal>,
    #[serde(rename = "transferFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_fee: Option<StringEncodedDecimal>,
    #[serde(default)]
    pub verified: bool,
}

impl SafetyResponse {
    pub fn builder() -> SafetyResponseBuilder {
        <SafetyResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SafetyResponseBuilder {
    burned_supply_pct: Option<StringEncodedDecimal>,
    buy_fee: Option<StringEncodedDecimal>,
    dex_paid: Option<bool>,
    freezable: Option<bool>,
    honeypot: Option<bool>,
    lp_locked: Option<bool>,
    lp_locked_pct: Option<StringEncodedDecimal>,
    max_tx_pct: Option<StringEncodedDecimal>,
    max_wallet_pct: Option<StringEncodedDecimal>,
    mintable: Option<bool>,
    proxy: Option<bool>,
    renounced: Option<bool>,
    sell_fee: Option<StringEncodedDecimal>,
    transfer_fee: Option<StringEncodedDecimal>,
    verified: Option<bool>,
}

impl SafetyResponseBuilder {
    pub fn burned_supply_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.burned_supply_pct = Some(value);
        self
    }

    pub fn buy_fee(mut self, value: StringEncodedDecimal) -> Self {
        self.buy_fee = Some(value);
        self
    }

    pub fn dex_paid(mut self, value: bool) -> Self {
        self.dex_paid = Some(value);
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

    pub fn lp_locked(mut self, value: bool) -> Self {
        self.lp_locked = Some(value);
        self
    }

    pub fn lp_locked_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.lp_locked_pct = Some(value);
        self
    }

    pub fn max_tx_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.max_tx_pct = Some(value);
        self
    }

    pub fn max_wallet_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.max_wallet_pct = Some(value);
        self
    }

    pub fn mintable(mut self, value: bool) -> Self {
        self.mintable = Some(value);
        self
    }

    pub fn proxy(mut self, value: bool) -> Self {
        self.proxy = Some(value);
        self
    }

    pub fn renounced(mut self, value: bool) -> Self {
        self.renounced = Some(value);
        self
    }

    pub fn sell_fee(mut self, value: StringEncodedDecimal) -> Self {
        self.sell_fee = Some(value);
        self
    }

    pub fn transfer_fee(mut self, value: StringEncodedDecimal) -> Self {
        self.transfer_fee = Some(value);
        self
    }

    pub fn verified(mut self, value: bool) -> Self {
        self.verified = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SafetyResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`burned_supply_pct`](SafetyResponseBuilder::burned_supply_pct)
    /// - [`dex_paid`](SafetyResponseBuilder::dex_paid)
    /// - [`freezable`](SafetyResponseBuilder::freezable)
    /// - [`honeypot`](SafetyResponseBuilder::honeypot)
    /// - [`lp_locked`](SafetyResponseBuilder::lp_locked)
    /// - [`mintable`](SafetyResponseBuilder::mintable)
    /// - [`proxy`](SafetyResponseBuilder::proxy)
    /// - [`renounced`](SafetyResponseBuilder::renounced)
    /// - [`verified`](SafetyResponseBuilder::verified)
    pub fn build(self) -> Result<SafetyResponse, BuildError> {
        Ok(SafetyResponse {
            burned_supply_pct: self
                .burned_supply_pct
                .ok_or_else(|| BuildError::missing_field("burned_supply_pct"))?,
            buy_fee: self.buy_fee,
            dex_paid: self
                .dex_paid
                .ok_or_else(|| BuildError::missing_field("dex_paid"))?,
            freezable: self
                .freezable
                .ok_or_else(|| BuildError::missing_field("freezable"))?,
            honeypot: self
                .honeypot
                .ok_or_else(|| BuildError::missing_field("honeypot"))?,
            lp_locked: self
                .lp_locked
                .ok_or_else(|| BuildError::missing_field("lp_locked"))?,
            lp_locked_pct: self.lp_locked_pct,
            max_tx_pct: self.max_tx_pct,
            max_wallet_pct: self.max_wallet_pct,
            mintable: self
                .mintable
                .ok_or_else(|| BuildError::missing_field("mintable"))?,
            proxy: self
                .proxy
                .ok_or_else(|| BuildError::missing_field("proxy"))?,
            renounced: self
                .renounced
                .ok_or_else(|| BuildError::missing_field("renounced"))?,
            sell_fee: self.sell_fee,
            transfer_fee: self.transfer_fee,
            verified: self
                .verified
                .ok_or_else(|| BuildError::missing_field("verified"))?,
        })
    }
}
