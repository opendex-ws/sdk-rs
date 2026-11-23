pub use crate::prelude::*;

/// Partial update for one bot chain configuration. Omitted fields remain unchanged; `sourceStrategy` is replaced or cleared as a whole.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BotChainConfigDiff {
    /// Partial update to the chain's buy settings. Omitted fields keep their current value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy: Option<BotBuyCoreDiff>,
    /// Replaces the whole source-sizing strategy, so an omitted buy or sell rule is dropped. Send `null` to clear it.
    #[serde(rename = "sourceStrategy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_strategy: Option<BotChainConfigDiffSourceStrategy>,
    /// Partial update to the chain's trade settings. Omitted fields keep their value, and a brand-new chain must supply all six.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade: Option<BotChainConfigDiffTrade>,
    /// Replaces the trading slot the bot executes from. Omit it to keep the current one.
    #[serde(rename = "walletAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_address: Option<Address>,
}

impl BotChainConfigDiff {
    pub fn builder() -> BotChainConfigDiffBuilder {
        <BotChainConfigDiffBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotChainConfigDiffBuilder {
    buy: Option<BotBuyCoreDiff>,
    source_strategy: Option<BotChainConfigDiffSourceStrategy>,
    trade: Option<BotChainConfigDiffTrade>,
    wallet_address: Option<Address>,
}

impl BotChainConfigDiffBuilder {
    pub fn buy(mut self, value: BotBuyCoreDiff) -> Self {
        self.buy = Some(value);
        self
    }

    pub fn source_strategy(mut self, value: BotChainConfigDiffSourceStrategy) -> Self {
        self.source_strategy = Some(value);
        self
    }

    pub fn trade(mut self, value: BotChainConfigDiffTrade) -> Self {
        self.trade = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotChainConfigDiff`].
    pub fn build(self) -> Result<BotChainConfigDiff, BuildError> {
        Ok(BotChainConfigDiff {
            buy: self.buy,
            source_strategy: self.source_strategy,
            trade: self.trade,
            wallet_address: self.wallet_address,
        })
    }
}
