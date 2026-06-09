pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WsHolderBalance {
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub balance: String,
    #[serde(rename = "blockNumber")]
    #[serde(default)]
    pub block_number: i64,
}

impl WsHolderBalance {
    pub fn builder() -> WsHolderBalanceBuilder {
        <WsHolderBalanceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsHolderBalanceBuilder {
    address: Option<String>,
    balance: Option<String>,
    block_number: Option<i64>,
}

impl WsHolderBalanceBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn balance(mut self, value: impl Into<String>) -> Self {
        self.balance = Some(value.into());
        self
    }

    pub fn block_number(mut self, value: i64) -> Self {
        self.block_number = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsHolderBalance`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](WsHolderBalanceBuilder::address)
    /// - [`balance`](WsHolderBalanceBuilder::balance)
    /// - [`block_number`](WsHolderBalanceBuilder::block_number)
    pub fn build(self) -> Result<WsHolderBalance, BuildError> {
        Ok(WsHolderBalance {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            balance: self
                .balance
                .ok_or_else(|| BuildError::missing_field("balance"))?,
            block_number: self
                .block_number
                .ok_or_else(|| BuildError::missing_field("block_number"))?,
        })
    }
}
