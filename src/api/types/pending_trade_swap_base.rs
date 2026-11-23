pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PendingTradeSwapBase {
    pub id: i64,
    /// address. Format depends on chain: base58 for Solana, hex 0x-prefixed for EVM chains.
    #[serde(rename = "pairAddress")]
    pub pair_address: String,
    #[serde(rename = "walletAddress")]
    pub wallet_address: Address,
}

impl PendingTradeSwapBase {
    pub fn builder() -> PendingTradeSwapBaseBuilder {
        <PendingTradeSwapBaseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PendingTradeSwapBaseBuilder {
    id: Option<i64>,
    pair_address: Option<String>,
    wallet_address: Option<Address>,
}

impl PendingTradeSwapBaseBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PendingTradeSwapBase`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](PendingTradeSwapBaseBuilder::id)
    /// - [`pair_address`](PendingTradeSwapBaseBuilder::pair_address)
    /// - [`wallet_address`](PendingTradeSwapBaseBuilder::wallet_address)
    pub fn build(self) -> Result<PendingTradeSwapBase, BuildError> {
        Ok(PendingTradeSwapBase {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
