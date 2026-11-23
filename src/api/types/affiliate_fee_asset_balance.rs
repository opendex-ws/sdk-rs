pub use crate::prelude::*;

/// One asset's available and reserved affiliate fee balance.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AffiliateFeeAssetBalance {
    /// Smallest-unit amount currently withdrawable.
    #[serde(rename = "availableAtomic")]
    pub available_atomic: String,
    /// Human-readable available amount.
    #[serde(rename = "availableDisplay")]
    pub available_display: String,
    /// Token decimals used for display.
    pub decimals: i64,
    /// Smallest-unit amount already reserved by an active coupon.
    #[serde(rename = "reservedAtomic")]
    pub reserved_atomic: String,
    /// Human-readable reserved amount.
    #[serde(rename = "reservedDisplay")]
    pub reserved_display: String,
    /// Token symbol. Set only in `chains[]` entries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    /// Token mint or legacy zero-address representation from FeeBalance.
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
}

impl AffiliateFeeAssetBalance {
    pub fn builder() -> AffiliateFeeAssetBalanceBuilder {
        <AffiliateFeeAssetBalanceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AffiliateFeeAssetBalanceBuilder {
    available_atomic: Option<String>,
    available_display: Option<String>,
    decimals: Option<i64>,
    reserved_atomic: Option<String>,
    reserved_display: Option<String>,
    symbol: Option<String>,
    token_address: Option<String>,
}

impl AffiliateFeeAssetBalanceBuilder {
    pub fn available_atomic(mut self, value: impl Into<String>) -> Self {
        self.available_atomic = Some(value.into());
        self
    }

    pub fn available_display(mut self, value: impl Into<String>) -> Self {
        self.available_display = Some(value.into());
        self
    }

    pub fn decimals(mut self, value: i64) -> Self {
        self.decimals = Some(value);
        self
    }

    pub fn reserved_atomic(mut self, value: impl Into<String>) -> Self {
        self.reserved_atomic = Some(value.into());
        self
    }

    pub fn reserved_display(mut self, value: impl Into<String>) -> Self {
        self.reserved_display = Some(value.into());
        self
    }

    pub fn symbol(mut self, value: impl Into<String>) -> Self {
        self.symbol = Some(value.into());
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AffiliateFeeAssetBalance`].
    /// This method will fail if any of the following fields are not set:
    /// - [`available_atomic`](AffiliateFeeAssetBalanceBuilder::available_atomic)
    /// - [`available_display`](AffiliateFeeAssetBalanceBuilder::available_display)
    /// - [`decimals`](AffiliateFeeAssetBalanceBuilder::decimals)
    /// - [`reserved_atomic`](AffiliateFeeAssetBalanceBuilder::reserved_atomic)
    /// - [`reserved_display`](AffiliateFeeAssetBalanceBuilder::reserved_display)
    /// - [`token_address`](AffiliateFeeAssetBalanceBuilder::token_address)
    pub fn build(self) -> Result<AffiliateFeeAssetBalance, BuildError> {
        Ok(AffiliateFeeAssetBalance {
            available_atomic: self
                .available_atomic
                .ok_or_else(|| BuildError::missing_field("available_atomic"))?,
            available_display: self
                .available_display
                .ok_or_else(|| BuildError::missing_field("available_display"))?,
            decimals: self
                .decimals
                .ok_or_else(|| BuildError::missing_field("decimals"))?,
            reserved_atomic: self
                .reserved_atomic
                .ok_or_else(|| BuildError::missing_field("reserved_atomic"))?,
            reserved_display: self
                .reserved_display
                .ok_or_else(|| BuildError::missing_field("reserved_display"))?,
            symbol: self.symbol,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
        })
    }
}
