pub use crate::prelude::*;

/// Withdrawable referral balance for a wallet on a specific chain.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReferralWithdrawableBalance {
    /// Address of the wallet holding the balance.
    pub address: String,
    /// Affiliate commission ready to withdraw, in the payout token's smallest units. The payout token is not included, so fetch its decimals before converting.
    #[serde(with = "crate::core::number_serializers")]
    pub balance: f64,
    /// Chain the balance is on.
    pub chain: ReferralWithdrawableBalanceChain,
}

impl ReferralWithdrawableBalance {
    pub fn builder() -> ReferralWithdrawableBalanceBuilder {
        <ReferralWithdrawableBalanceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReferralWithdrawableBalanceBuilder {
    address: Option<String>,
    balance: Option<f64>,
    chain: Option<ReferralWithdrawableBalanceChain>,
}

impl ReferralWithdrawableBalanceBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn balance(mut self, value: f64) -> Self {
        self.balance = Some(value);
        self
    }

    pub fn chain(mut self, value: ReferralWithdrawableBalanceChain) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReferralWithdrawableBalance`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](ReferralWithdrawableBalanceBuilder::address)
    /// - [`balance`](ReferralWithdrawableBalanceBuilder::balance)
    /// - [`chain`](ReferralWithdrawableBalanceBuilder::chain)
    pub fn build(self) -> Result<ReferralWithdrawableBalance, BuildError> {
        Ok(ReferralWithdrawableBalance {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            balance: self
                .balance
                .ok_or_else(|| BuildError::missing_field("balance"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
        })
    }
}
