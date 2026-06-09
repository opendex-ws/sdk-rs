pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct V2BalanceUpdate {
    #[serde(default)]
    pub balances: Vec<V2TokenBalance>,
    #[serde(default)]
    pub chain: String,
    #[serde(rename = "walletAddress")]
    #[serde(default)]
    pub wallet_address: Address,
}

impl V2BalanceUpdate {
    pub fn builder() -> V2BalanceUpdateBuilder {
        <V2BalanceUpdateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct V2BalanceUpdateBuilder {
    balances: Option<Vec<V2TokenBalance>>,
    chain: Option<String>,
    wallet_address: Option<Address>,
}

impl V2BalanceUpdateBuilder {
    pub fn balances(mut self, value: Vec<V2TokenBalance>) -> Self {
        self.balances = Some(value);
        self
    }

    pub fn chain(mut self, value: impl Into<String>) -> Self {
        self.chain = Some(value.into());
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`V2BalanceUpdate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`balances`](V2BalanceUpdateBuilder::balances)
    /// - [`chain`](V2BalanceUpdateBuilder::chain)
    /// - [`wallet_address`](V2BalanceUpdateBuilder::wallet_address)
    pub fn build(self) -> Result<V2BalanceUpdate, BuildError> {
        Ok(V2BalanceUpdate {
            balances: self
                .balances
                .ok_or_else(|| BuildError::missing_field("balances"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
