pub use crate::prelude::*;

/// Request to withdraw affiliate commissions or cashback to an authorized wallet on a supported chain.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WithdrawRequest {
    /// Wallet address that receives the withdrawal. It must belong to the authenticated user.
    pub address: Address,
    /// Chain to withdraw on.
    pub chain: Chain,
}

impl WithdrawRequest {
    pub fn builder() -> WithdrawRequestBuilder {
        <WithdrawRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WithdrawRequestBuilder {
    address: Option<Address>,
    chain: Option<Chain>,
}

impl WithdrawRequestBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WithdrawRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](WithdrawRequestBuilder::address)
    /// - [`chain`](WithdrawRequestBuilder::chain)
    pub fn build(self) -> Result<WithdrawRequest, BuildError> {
        Ok(WithdrawRequest {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
        })
    }
}
