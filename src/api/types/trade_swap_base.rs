pub use crate::prelude::*;

/// Common identifying information for a pending or executed swap, including its swap ID, execution wallet, and selected trading-pair address. For a confirmed swap, it may also include a snapshot of the take-profit or stop-loss target associated with that swap.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradeSwapBase {
    /// Identifier of the swap.
    pub id: i64,
    /// Address of the pair the swap ran on.
    #[serde(rename = "pairAddress")]
    pub pair_address: String,
    /// The target that triggered this swap, when one did.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<TradeSwapTargetSnapshot>,
    /// Address of the wallet that executed the swap.
    #[serde(rename = "walletAddress")]
    pub wallet_address: Address,
}

impl TradeSwapBase {
    pub fn builder() -> TradeSwapBaseBuilder {
        <TradeSwapBaseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeSwapBaseBuilder {
    id: Option<i64>,
    pair_address: Option<String>,
    target: Option<TradeSwapTargetSnapshot>,
    wallet_address: Option<Address>,
}

impl TradeSwapBaseBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    pub fn target(mut self, value: TradeSwapTargetSnapshot) -> Self {
        self.target = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeSwapBase`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](TradeSwapBaseBuilder::id)
    /// - [`pair_address`](TradeSwapBaseBuilder::pair_address)
    /// - [`wallet_address`](TradeSwapBaseBuilder::wallet_address)
    pub fn build(self) -> Result<TradeSwapBase, BuildError> {
        Ok(TradeSwapBase {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            target: self.target,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
