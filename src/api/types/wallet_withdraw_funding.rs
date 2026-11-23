pub use crate::prelude::*;

/// EVM funding quote. The wallet pays gas when it has enough native coin. Otherwise, the sponsor charges the estimated network cost in the fee token, plus 30%, rounded up.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WalletWithdrawFunding {
    /// Quote expiry as Unix time in seconds. Prepare again after this time.
    #[serde(rename = "expiresAt")]
    pub expires_at: i64,
    /// Quoted fee as a decimal string in token base units. Zero when the wallet pays gas.
    #[serde(rename = "feeAmountBaseUnits")]
    pub fee_amount_base_units: String,
    /// Fee token contract address. Absent when the wallet pays gas. RH sponsorship uses USDG.
    #[serde(rename = "feeTokenAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_token_address: Option<String>,
    /// Who supplies native gas for the withdrawal.
    pub mode: WalletWithdrawFundingMode,
    /// Recipient amount as a decimal string in asset base units, after any fee deduction.
    #[serde(rename = "recipientAmountBaseUnits")]
    pub recipient_amount_base_units: String,
    /// Whether the first sponsored withdrawal includes account setup. No extra signature is required.
    #[serde(rename = "requiresSetup")]
    pub requires_setup: bool,
}

impl WalletWithdrawFunding {
    pub fn builder() -> WalletWithdrawFundingBuilder {
        <WalletWithdrawFundingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletWithdrawFundingBuilder {
    expires_at: Option<i64>,
    fee_amount_base_units: Option<String>,
    fee_token_address: Option<String>,
    mode: Option<WalletWithdrawFundingMode>,
    recipient_amount_base_units: Option<String>,
    requires_setup: Option<bool>,
}

impl WalletWithdrawFundingBuilder {
    pub fn expires_at(mut self, value: i64) -> Self {
        self.expires_at = Some(value);
        self
    }

    pub fn fee_amount_base_units(mut self, value: impl Into<String>) -> Self {
        self.fee_amount_base_units = Some(value.into());
        self
    }

    pub fn fee_token_address(mut self, value: impl Into<String>) -> Self {
        self.fee_token_address = Some(value.into());
        self
    }

    pub fn mode(mut self, value: WalletWithdrawFundingMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn recipient_amount_base_units(mut self, value: impl Into<String>) -> Self {
        self.recipient_amount_base_units = Some(value.into());
        self
    }

    pub fn requires_setup(mut self, value: bool) -> Self {
        self.requires_setup = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletWithdrawFunding`].
    /// This method will fail if any of the following fields are not set:
    /// - [`expires_at`](WalletWithdrawFundingBuilder::expires_at)
    /// - [`fee_amount_base_units`](WalletWithdrawFundingBuilder::fee_amount_base_units)
    /// - [`mode`](WalletWithdrawFundingBuilder::mode)
    /// - [`recipient_amount_base_units`](WalletWithdrawFundingBuilder::recipient_amount_base_units)
    /// - [`requires_setup`](WalletWithdrawFundingBuilder::requires_setup)
    pub fn build(self) -> Result<WalletWithdrawFunding, BuildError> {
        Ok(WalletWithdrawFunding {
            expires_at: self
                .expires_at
                .ok_or_else(|| BuildError::missing_field("expires_at"))?,
            fee_amount_base_units: self
                .fee_amount_base_units
                .ok_or_else(|| BuildError::missing_field("fee_amount_base_units"))?,
            fee_token_address: self.fee_token_address,
            mode: self.mode.ok_or_else(|| BuildError::missing_field("mode"))?,
            recipient_amount_base_units: self
                .recipient_amount_base_units
                .ok_or_else(|| BuildError::missing_field("recipient_amount_base_units"))?,
            requires_setup: self
                .requires_setup
                .ok_or_else(|| BuildError::missing_field("requires_setup"))?,
        })
    }
}
