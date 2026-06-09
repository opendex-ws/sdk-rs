pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WithdrawRequest {
    #[serde(default)]
    pub address: Address,
    pub chain: SupportedChainName,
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
    chain: Option<SupportedChainName>,
}

impl WithdrawRequestBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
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
