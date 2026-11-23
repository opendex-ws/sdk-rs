pub use crate::prelude::*;

/// Partial update for buy settings in a bot chain configuration. For an existing configuration, omitted fields preserve their current values; set `amount` to `null` to clear fixed sizing, or `strategy` to `null` to preserve the current strategy.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BotBuyCoreDiff {
    /// Replaces the fixed buy amount. Send `null` to drop it and size buys from `sourceStrategy.buy` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<BotBuyCoreDiffAmount>,
    /// What the bot funds its buys with. Absent leaves the current choice.
    #[serde(rename = "buyWith")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_with: Option<BotBuyCoreDiffBuyWith>,
    /// Replaces the buy strategy. On a brand-new chain it defaults to `MARKET`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strategy: Option<BotBuyCoreDiffStrategy>,
}

impl BotBuyCoreDiff {
    pub fn builder() -> BotBuyCoreDiffBuilder {
        <BotBuyCoreDiffBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotBuyCoreDiffBuilder {
    amount: Option<BotBuyCoreDiffAmount>,
    buy_with: Option<BotBuyCoreDiffBuyWith>,
    strategy: Option<BotBuyCoreDiffStrategy>,
}

impl BotBuyCoreDiffBuilder {
    pub fn amount(mut self, value: BotBuyCoreDiffAmount) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn buy_with(mut self, value: BotBuyCoreDiffBuyWith) -> Self {
        self.buy_with = Some(value);
        self
    }

    pub fn strategy(mut self, value: BotBuyCoreDiffStrategy) -> Self {
        self.strategy = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotBuyCoreDiff`].
    pub fn build(self) -> Result<BotBuyCoreDiff, BuildError> {
        Ok(BotBuyCoreDiff {
            amount: self.amount,
            buy_with: self.buy_with,
            strategy: self.strategy,
        })
    }
}
