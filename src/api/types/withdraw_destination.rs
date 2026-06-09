pub use crate::prelude::*;

/// A wallet address with accrued referral commission balance available for withdrawal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WithdrawDestination {
    /// The wallet address that earned the commission.
    #[serde(default)]
    pub address: String,
    /// Accrued commission balance in the chain's native peg token (e.g. WSOL, WETH).
    #[serde(default)]
    pub balance: StringEncodedDecimal,
    /// The blockchain network the commission was earned on.
    pub chain: SupportedChainName,
}

impl WithdrawDestination {
    pub fn builder() -> WithdrawDestinationBuilder {
        <WithdrawDestinationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WithdrawDestinationBuilder {
    address: Option<String>,
    balance: Option<StringEncodedDecimal>,
    chain: Option<SupportedChainName>,
}

impl WithdrawDestinationBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn balance(mut self, value: StringEncodedDecimal) -> Self {
        self.balance = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WithdrawDestination`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](WithdrawDestinationBuilder::address)
    /// - [`balance`](WithdrawDestinationBuilder::balance)
    /// - [`chain`](WithdrawDestinationBuilder::chain)
    pub fn build(self) -> Result<WithdrawDestination, BuildError> {
        Ok(WithdrawDestination {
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
