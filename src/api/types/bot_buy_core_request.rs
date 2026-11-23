pub use crate::prelude::*;

/// Configuration for a bot's fixed buy amount and price strategy. The amount can be a positive value in the chain's native currency or in USD; the strategy can be MARKET, DIP, or LIMIT.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BotBuyCoreRequest {
    /// Fixed amount to spend on each buy. Non-wallet bots require it; wallet bots need exactly one of it and `sourceStrategy.buy`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<BotBuyCoreRequestAmount>,
    /// What the bot funds its buys with. Optional and defaults to `NATIVE`.
    #[serde(rename = "buyWith")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_with: Option<BotBuyCoreRequestBuyWith>,
    /// When to buy: `MARKET` right away, `DIP` after a fall of `dipPct`, or `LIMIT` at `priceUsd`. Defaults to `MARKET`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strategy: Option<BotBuyCoreRequestStrategy>,
}

impl BotBuyCoreRequest {
    pub fn builder() -> BotBuyCoreRequestBuilder {
        <BotBuyCoreRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotBuyCoreRequestBuilder {
    amount: Option<BotBuyCoreRequestAmount>,
    buy_with: Option<BotBuyCoreRequestBuyWith>,
    strategy: Option<BotBuyCoreRequestStrategy>,
}

impl BotBuyCoreRequestBuilder {
    pub fn amount(mut self, value: BotBuyCoreRequestAmount) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn buy_with(mut self, value: BotBuyCoreRequestBuyWith) -> Self {
        self.buy_with = Some(value);
        self
    }

    pub fn strategy(mut self, value: BotBuyCoreRequestStrategy) -> Self {
        self.strategy = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotBuyCoreRequest`].
    pub fn build(self) -> Result<BotBuyCoreRequest, BuildError> {
        Ok(BotBuyCoreRequest {
            amount: self.amount,
            buy_with: self.buy_with,
            strategy: self.strategy,
        })
    }
}
