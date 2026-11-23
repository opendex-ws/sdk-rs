pub use crate::prelude::*;

/// Defines the amount and execution strategy for a bot buy.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BotBuyCore {
    /// Fixed amount to spend on each buy. Non-wallet bots require it; wallet bots need exactly one of it and `sourceStrategy.buy`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<BotBuyCoreAmount>,
    /// What the bot funds its buys with. Optional and defaults to `NATIVE`.
    #[serde(rename = "buyWith")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_with: Option<BotBuyCoreBuyWith>,
    /// When to buy: `MARKET` right away, `DIP` after a fall of `dipPct`, or `LIMIT` at `priceUsd`. Defaults to `MARKET`.
    pub strategy: BotBuyCoreStrategy,
}

impl BotBuyCore {
    pub fn builder() -> BotBuyCoreBuilder {
        <BotBuyCoreBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotBuyCoreBuilder {
    amount: Option<BotBuyCoreAmount>,
    buy_with: Option<BotBuyCoreBuyWith>,
    strategy: Option<BotBuyCoreStrategy>,
}

impl BotBuyCoreBuilder {
    pub fn amount(mut self, value: BotBuyCoreAmount) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn buy_with(mut self, value: BotBuyCoreBuyWith) -> Self {
        self.buy_with = Some(value);
        self
    }

    pub fn strategy(mut self, value: BotBuyCoreStrategy) -> Self {
        self.strategy = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotBuyCore`].
    /// This method will fail if any of the following fields are not set:
    /// - [`strategy`](BotBuyCoreBuilder::strategy)
    pub fn build(self) -> Result<BotBuyCore, BuildError> {
        Ok(BotBuyCore {
            amount: self.amount,
            buy_with: self.buy_with,
            strategy: self
                .strategy
                .ok_or_else(|| BuildError::missing_field("strategy"))?,
        })
    }
}
