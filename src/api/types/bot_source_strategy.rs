pub use crate::prelude::*;

/// Independent source-based buy and sell sizing rules for a wallet-source bot.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BotSourceStrategy {
    /// How much to buy when the source wallet buys. `SOURCE_TRADE_PROPORTION` scales the source's native input; `WALLET_BALANCE_PERCENT` spends a share of the copying wallet's native balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy: Option<BotSourceStrategyBuy>,
    /// How much to sell when the source wallet sells. `SOURCE_TRADE_PROPORTION` scales the source's sell and is capped by the bot's position; `BOT_POSITION_PERCENT` sells a share of that position.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell: Option<BotSourceStrategySell>,
}

impl BotSourceStrategy {
    pub fn builder() -> BotSourceStrategyBuilder {
        <BotSourceStrategyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotSourceStrategyBuilder {
    buy: Option<BotSourceStrategyBuy>,
    sell: Option<BotSourceStrategySell>,
}

impl BotSourceStrategyBuilder {
    pub fn buy(mut self, value: BotSourceStrategyBuy) -> Self {
        self.buy = Some(value);
        self
    }

    pub fn sell(mut self, value: BotSourceStrategySell) -> Self {
        self.sell = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotSourceStrategy`].
    pub fn build(self) -> Result<BotSourceStrategy, BuildError> {
        Ok(BotSourceStrategy {
            buy: self.buy,
            sell: self.sell,
        })
    }
}
