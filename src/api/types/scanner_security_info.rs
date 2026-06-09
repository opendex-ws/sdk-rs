pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ScannerSecurityInfo {
    #[serde(rename = "buyTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_tax: Option<f64>,
    #[serde(rename = "contractRenounced")]
    #[serde(default)]
    pub contract_renounced: bool,
    #[serde(rename = "contractVerified")]
    #[serde(default)]
    pub contract_verified: bool,
    #[serde(rename = "freezeAuthorityDisabled")]
    #[serde(default)]
    pub freeze_authority_disabled: bool,
    #[serde(rename = "isHoneypot")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_honeypot: Option<bool>,
    #[serde(rename = "lpLocked")]
    #[serde(default)]
    pub lp_locked: bool,
    #[serde(rename = "lpLockedPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lp_locked_pct: Option<StringEncodedDecimal>,
    #[serde(rename = "mintAuthorityDisabled")]
    #[serde(default)]
    pub mint_authority_disabled: bool,
    #[serde(rename = "sellTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_tax: Option<f64>,
}

impl ScannerSecurityInfo {
    pub fn builder() -> ScannerSecurityInfoBuilder {
        <ScannerSecurityInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerSecurityInfoBuilder {
    buy_tax: Option<f64>,
    contract_renounced: Option<bool>,
    contract_verified: Option<bool>,
    freeze_authority_disabled: Option<bool>,
    is_honeypot: Option<bool>,
    lp_locked: Option<bool>,
    lp_locked_pct: Option<StringEncodedDecimal>,
    mint_authority_disabled: Option<bool>,
    sell_tax: Option<f64>,
}

impl ScannerSecurityInfoBuilder {
    pub fn buy_tax(mut self, value: f64) -> Self {
        self.buy_tax = Some(value);
        self
    }

    pub fn contract_renounced(mut self, value: bool) -> Self {
        self.contract_renounced = Some(value);
        self
    }

    pub fn contract_verified(mut self, value: bool) -> Self {
        self.contract_verified = Some(value);
        self
    }

    pub fn freeze_authority_disabled(mut self, value: bool) -> Self {
        self.freeze_authority_disabled = Some(value);
        self
    }

    pub fn is_honeypot(mut self, value: bool) -> Self {
        self.is_honeypot = Some(value);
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

    pub fn mint_authority_disabled(mut self, value: bool) -> Self {
        self.mint_authority_disabled = Some(value);
        self
    }

    pub fn sell_tax(mut self, value: f64) -> Self {
        self.sell_tax = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerSecurityInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`contract_renounced`](ScannerSecurityInfoBuilder::contract_renounced)
    /// - [`contract_verified`](ScannerSecurityInfoBuilder::contract_verified)
    /// - [`freeze_authority_disabled`](ScannerSecurityInfoBuilder::freeze_authority_disabled)
    /// - [`lp_locked`](ScannerSecurityInfoBuilder::lp_locked)
    /// - [`mint_authority_disabled`](ScannerSecurityInfoBuilder::mint_authority_disabled)
    pub fn build(self) -> Result<ScannerSecurityInfo, BuildError> {
        Ok(ScannerSecurityInfo {
            buy_tax: self.buy_tax,
            contract_renounced: self
                .contract_renounced
                .ok_or_else(|| BuildError::missing_field("contract_renounced"))?,
            contract_verified: self
                .contract_verified
                .ok_or_else(|| BuildError::missing_field("contract_verified"))?,
            freeze_authority_disabled: self
                .freeze_authority_disabled
                .ok_or_else(|| BuildError::missing_field("freeze_authority_disabled"))?,
            is_honeypot: self.is_honeypot,
            lp_locked: self
                .lp_locked
                .ok_or_else(|| BuildError::missing_field("lp_locked"))?,
            lp_locked_pct: self.lp_locked_pct,
            mint_authority_disabled: self
                .mint_authority_disabled
                .ok_or_else(|| BuildError::missing_field("mint_authority_disabled"))?,
            sell_tax: self.sell_tax,
        })
    }
}
