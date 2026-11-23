pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RingsLinkRow {
    pub decimals: i64,
    #[serde(rename = "depositAmount")]
    pub deposit_amount: String,
    #[serde(rename = "depositId")]
    pub deposit_id: String,
    #[serde(rename = "depositTime")]
    pub deposit_time: i64,
    #[serde(rename = "depositWallet")]
    pub deposit_wallet: String,
    #[serde(rename = "gapSeconds")]
    pub gap_seconds: i64,
    pub label: RingsLinkRowLabel,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mint: Option<String>,
    pub reasons: Vec<String>,
    #[serde(rename = "withdrawAmount")]
    pub withdraw_amount: String,
    #[serde(rename = "withdrawId")]
    pub withdraw_id: String,
    #[serde(rename = "withdrawTime")]
    pub withdraw_time: i64,
    #[serde(rename = "withdrawWallet")]
    pub withdraw_wallet: String,
}

impl RingsLinkRow {
    pub fn builder() -> RingsLinkRowBuilder {
        <RingsLinkRowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsLinkRowBuilder {
    decimals: Option<i64>,
    deposit_amount: Option<String>,
    deposit_id: Option<String>,
    deposit_time: Option<i64>,
    deposit_wallet: Option<String>,
    gap_seconds: Option<i64>,
    label: Option<RingsLinkRowLabel>,
    mint: Option<String>,
    reasons: Option<Vec<String>>,
    withdraw_amount: Option<String>,
    withdraw_id: Option<String>,
    withdraw_time: Option<i64>,
    withdraw_wallet: Option<String>,
}

impl RingsLinkRowBuilder {
    pub fn decimals(mut self, value: i64) -> Self {
        self.decimals = Some(value);
        self
    }

    pub fn deposit_amount(mut self, value: impl Into<String>) -> Self {
        self.deposit_amount = Some(value.into());
        self
    }

    pub fn deposit_id(mut self, value: impl Into<String>) -> Self {
        self.deposit_id = Some(value.into());
        self
    }

    pub fn deposit_time(mut self, value: i64) -> Self {
        self.deposit_time = Some(value);
        self
    }

    pub fn deposit_wallet(mut self, value: impl Into<String>) -> Self {
        self.deposit_wallet = Some(value.into());
        self
    }

    pub fn gap_seconds(mut self, value: i64) -> Self {
        self.gap_seconds = Some(value);
        self
    }

    pub fn label(mut self, value: RingsLinkRowLabel) -> Self {
        self.label = Some(value);
        self
    }

    pub fn mint(mut self, value: impl Into<String>) -> Self {
        self.mint = Some(value.into());
        self
    }

    pub fn reasons(mut self, value: Vec<String>) -> Self {
        self.reasons = Some(value);
        self
    }

    pub fn withdraw_amount(mut self, value: impl Into<String>) -> Self {
        self.withdraw_amount = Some(value.into());
        self
    }

    pub fn withdraw_id(mut self, value: impl Into<String>) -> Self {
        self.withdraw_id = Some(value.into());
        self
    }

    pub fn withdraw_time(mut self, value: i64) -> Self {
        self.withdraw_time = Some(value);
        self
    }

    pub fn withdraw_wallet(mut self, value: impl Into<String>) -> Self {
        self.withdraw_wallet = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RingsLinkRow`].
    /// This method will fail if any of the following fields are not set:
    /// - [`decimals`](RingsLinkRowBuilder::decimals)
    /// - [`deposit_amount`](RingsLinkRowBuilder::deposit_amount)
    /// - [`deposit_id`](RingsLinkRowBuilder::deposit_id)
    /// - [`deposit_time`](RingsLinkRowBuilder::deposit_time)
    /// - [`deposit_wallet`](RingsLinkRowBuilder::deposit_wallet)
    /// - [`gap_seconds`](RingsLinkRowBuilder::gap_seconds)
    /// - [`label`](RingsLinkRowBuilder::label)
    /// - [`reasons`](RingsLinkRowBuilder::reasons)
    /// - [`withdraw_amount`](RingsLinkRowBuilder::withdraw_amount)
    /// - [`withdraw_id`](RingsLinkRowBuilder::withdraw_id)
    /// - [`withdraw_time`](RingsLinkRowBuilder::withdraw_time)
    /// - [`withdraw_wallet`](RingsLinkRowBuilder::withdraw_wallet)
    pub fn build(self) -> Result<RingsLinkRow, BuildError> {
        Ok(RingsLinkRow {
            decimals: self
                .decimals
                .ok_or_else(|| BuildError::missing_field("decimals"))?,
            deposit_amount: self
                .deposit_amount
                .ok_or_else(|| BuildError::missing_field("deposit_amount"))?,
            deposit_id: self
                .deposit_id
                .ok_or_else(|| BuildError::missing_field("deposit_id"))?,
            deposit_time: self
                .deposit_time
                .ok_or_else(|| BuildError::missing_field("deposit_time"))?,
            deposit_wallet: self
                .deposit_wallet
                .ok_or_else(|| BuildError::missing_field("deposit_wallet"))?,
            gap_seconds: self
                .gap_seconds
                .ok_or_else(|| BuildError::missing_field("gap_seconds"))?,
            label: self
                .label
                .ok_or_else(|| BuildError::missing_field("label"))?,
            mint: self.mint,
            reasons: self
                .reasons
                .ok_or_else(|| BuildError::missing_field("reasons"))?,
            withdraw_amount: self
                .withdraw_amount
                .ok_or_else(|| BuildError::missing_field("withdraw_amount"))?,
            withdraw_id: self
                .withdraw_id
                .ok_or_else(|| BuildError::missing_field("withdraw_id"))?,
            withdraw_time: self
                .withdraw_time
                .ok_or_else(|| BuildError::missing_field("withdraw_time"))?,
            withdraw_wallet: self
                .withdraw_wallet
                .ok_or_else(|| BuildError::missing_field("withdraw_wallet"))?,
        })
    }
}
