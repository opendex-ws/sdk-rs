pub use crate::prelude::*;

/// Token contract security checks. Set a field to `true` to require that condition.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SecurityFilter {
    /// Only include tokens where freeze authority is disabled (Solana).
    #[serde(rename = "freezeAuthorityDisabled")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub freeze_authority_disabled: Option<bool>,
    /// Exclude tokens currently on a bonding curve (Pump.fun, Meteora Bonding Curve, Raydium Launch, etc).
    #[serde(rename = "hideBondingCurve")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_bonding_curve: Option<bool>,
    /// Exclude tokens that graduated from a bonding curve (Pump.fun, Meteora Bonding Curve, Raydium Launch, etc).
    #[serde(rename = "hideBondingCurveGraduated")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_bonding_curve_graduated: Option<bool>,
    /// Only include tokens where contract ownership is renounced (EVM).
    #[serde(rename = "isRenounced")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_renounced: Option<bool>,
    /// Only include tokens with verified source code.
    #[serde(rename = "isVerified")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_verified: Option<bool>,
    /// Only include tokens with locked liquidity.
    #[serde(rename = "lpLocked")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lp_locked: Option<bool>,
    /// Maximum percentage of supply the dev wallet can hold (0-100).
    #[serde(rename = "maxDevWalletPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_dev_wallet_percent: Option<f64>,
    /// Maximum percentage of supply per transaction (maxTx check, 0-100).
    #[serde(rename = "maxTxPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tx_percent: Option<f64>,
    /// Maximum percentage of supply any single wallet can hold (maxWallet check, 0-100).
    #[serde(rename = "maxWalletPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_wallet_percent: Option<f64>,
    /// Only include tokens where mint authority is disabled (Solana).
    #[serde(rename = "mintAuthorityDisabled")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mint_authority_disabled: Option<bool>,
    /// Exclude tokens flagged as honeypots.
    #[serde(rename = "notHoneypot")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_honeypot: Option<bool>,
    /// Exclude tokens using proxy contracts (EVM).
    #[serde(rename = "notProxy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_proxy: Option<bool>,
}

impl SecurityFilter {
    pub fn builder() -> SecurityFilterBuilder {
        <SecurityFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SecurityFilterBuilder {
    freeze_authority_disabled: Option<bool>,
    hide_bonding_curve: Option<bool>,
    hide_bonding_curve_graduated: Option<bool>,
    is_renounced: Option<bool>,
    is_verified: Option<bool>,
    lp_locked: Option<bool>,
    max_dev_wallet_percent: Option<f64>,
    max_tx_percent: Option<f64>,
    max_wallet_percent: Option<f64>,
    mint_authority_disabled: Option<bool>,
    not_honeypot: Option<bool>,
    not_proxy: Option<bool>,
}

impl SecurityFilterBuilder {
    pub fn freeze_authority_disabled(mut self, value: bool) -> Self {
        self.freeze_authority_disabled = Some(value);
        self
    }

    pub fn hide_bonding_curve(mut self, value: bool) -> Self {
        self.hide_bonding_curve = Some(value);
        self
    }

    pub fn hide_bonding_curve_graduated(mut self, value: bool) -> Self {
        self.hide_bonding_curve_graduated = Some(value);
        self
    }

    pub fn is_renounced(mut self, value: bool) -> Self {
        self.is_renounced = Some(value);
        self
    }

    pub fn is_verified(mut self, value: bool) -> Self {
        self.is_verified = Some(value);
        self
    }

    pub fn lp_locked(mut self, value: bool) -> Self {
        self.lp_locked = Some(value);
        self
    }

    pub fn max_dev_wallet_percent(mut self, value: f64) -> Self {
        self.max_dev_wallet_percent = Some(value);
        self
    }

    pub fn max_tx_percent(mut self, value: f64) -> Self {
        self.max_tx_percent = Some(value);
        self
    }

    pub fn max_wallet_percent(mut self, value: f64) -> Self {
        self.max_wallet_percent = Some(value);
        self
    }

    pub fn mint_authority_disabled(mut self, value: bool) -> Self {
        self.mint_authority_disabled = Some(value);
        self
    }

    pub fn not_honeypot(mut self, value: bool) -> Self {
        self.not_honeypot = Some(value);
        self
    }

    pub fn not_proxy(mut self, value: bool) -> Self {
        self.not_proxy = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SecurityFilter`].
    pub fn build(self) -> Result<SecurityFilter, BuildError> {
        Ok(SecurityFilter {
            freeze_authority_disabled: self.freeze_authority_disabled,
            hide_bonding_curve: self.hide_bonding_curve,
            hide_bonding_curve_graduated: self.hide_bonding_curve_graduated,
            is_renounced: self.is_renounced,
            is_verified: self.is_verified,
            lp_locked: self.lp_locked,
            max_dev_wallet_percent: self.max_dev_wallet_percent,
            max_tx_percent: self.max_tx_percent,
            max_wallet_percent: self.max_wallet_percent,
            mint_authority_disabled: self.mint_authority_disabled,
            not_honeypot: self.not_honeypot,
            not_proxy: self.not_proxy,
        })
    }
}
