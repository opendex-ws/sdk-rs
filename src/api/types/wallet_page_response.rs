pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WalletPageResponse {
    /// Fee rates for all supported chains.
    #[serde(rename = "feeRates")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_rates: Option<Vec<ChainFeeRateResponse>>,
    /// JWT token. Present only in the login (`POST`) response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// Sum of `totalValueUsd` across all wallet slots.
    #[serde(rename = "totalValueUsd")]
    #[serde(default)]
    pub total_value_usd: StringEncodedDecimal,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<WalletsResponse>,
    /// Addresses eligible for commission withdrawal, with accrued balances.
    /// Merges current `FeeBalance` entries with legacy `Fee` aggregates.
    #[serde(rename = "withdrawDestinations")]
    #[serde(default)]
    pub withdraw_destinations: Vec<WithdrawDestination>,
}

impl WalletPageResponse {
    pub fn builder() -> WalletPageResponseBuilder {
        <WalletPageResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletPageResponseBuilder {
    fee_rates: Option<Vec<ChainFeeRateResponse>>,
    token: Option<String>,
    total_value_usd: Option<StringEncodedDecimal>,
    wallets: Option<WalletsResponse>,
    withdraw_destinations: Option<Vec<WithdrawDestination>>,
}

impl WalletPageResponseBuilder {
    pub fn fee_rates(mut self, value: Vec<ChainFeeRateResponse>) -> Self {
        self.fee_rates = Some(value);
        self
    }

    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    pub fn total_value_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.total_value_usd = Some(value);
        self
    }

    pub fn wallets(mut self, value: WalletsResponse) -> Self {
        self.wallets = Some(value);
        self
    }

    pub fn withdraw_destinations(mut self, value: Vec<WithdrawDestination>) -> Self {
        self.withdraw_destinations = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletPageResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`total_value_usd`](WalletPageResponseBuilder::total_value_usd)
    /// - [`withdraw_destinations`](WalletPageResponseBuilder::withdraw_destinations)
    pub fn build(self) -> Result<WalletPageResponse, BuildError> {
        Ok(WalletPageResponse {
            fee_rates: self.fee_rates,
            token: self.token,
            total_value_usd: self
                .total_value_usd
                .ok_or_else(|| BuildError::missing_field("total_value_usd"))?,
            wallets: self.wallets,
            withdraw_destinations: self
                .withdraw_destinations
                .ok_or_else(|| BuildError::missing_field("withdraw_destinations"))?,
        })
    }
}
