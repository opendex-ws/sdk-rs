pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BotChainConfigDiffSourceStrategy {
    /// Source-trade buy-sizing rule. Use `SOURCE_TRADE_PROPORTION` with `proportion` or `WALLET_BALANCE_PERCENT` with `pct`; these variants are mutually exclusive. Because the enclosing `sourceStrategy` is replaced as a whole, omitting `buy` from a supplied strategy removes any previous source buy rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy: Option<BotChainConfigDiffSourceStrategyBuy>,
    /// Optional source-trade sell-sizing rule. Use `SOURCE_TRADE_PROPORTION` with `proportion` to size from the source trade, or `BOT_POSITION_PERCENT` with `pct` to size from the bot's remaining position. Omitting `sell` in a replacement strategy disables source-based sells. Source-trade results are capped at the remaining position; a computed zero amount submits no swap and is treated as fully sold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell: Option<BotChainConfigDiffSourceStrategySell>,
}

impl BotChainConfigDiffSourceStrategy {
    pub fn builder() -> BotChainConfigDiffSourceStrategyBuilder {
        <BotChainConfigDiffSourceStrategyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotChainConfigDiffSourceStrategyBuilder {
    buy: Option<BotChainConfigDiffSourceStrategyBuy>,
    sell: Option<BotChainConfigDiffSourceStrategySell>,
}

impl BotChainConfigDiffSourceStrategyBuilder {
    pub fn buy(mut self, value: BotChainConfigDiffSourceStrategyBuy) -> Self {
        self.buy = Some(value);
        self
    }

    pub fn sell(mut self, value: BotChainConfigDiffSourceStrategySell) -> Self {
        self.sell = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotChainConfigDiffSourceStrategy`].
    pub fn build(self) -> Result<BotChainConfigDiffSourceStrategy, BuildError> {
        Ok(BotChainConfigDiffSourceStrategy {
            buy: self.buy,
            sell: self.sell,
        })
    }
}
