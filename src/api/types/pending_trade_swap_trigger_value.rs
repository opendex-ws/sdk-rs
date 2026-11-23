pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PendingTradeSwapTriggerValue {
    #[serde(rename = "marketCap")]
    pub market_cap: PendingTradeSwapTriggerValueMarketCap,
    pub price: PendingTradeSwapTriggerValuePrice,
}

impl PendingTradeSwapTriggerValue {
    pub fn builder() -> PendingTradeSwapTriggerValueBuilder {
        <PendingTradeSwapTriggerValueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PendingTradeSwapTriggerValueBuilder {
    market_cap: Option<PendingTradeSwapTriggerValueMarketCap>,
    price: Option<PendingTradeSwapTriggerValuePrice>,
}

impl PendingTradeSwapTriggerValueBuilder {
    pub fn market_cap(mut self, value: PendingTradeSwapTriggerValueMarketCap) -> Self {
        self.market_cap = Some(value);
        self
    }

    pub fn price(mut self, value: PendingTradeSwapTriggerValuePrice) -> Self {
        self.price = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PendingTradeSwapTriggerValue`].
    /// This method will fail if any of the following fields are not set:
    /// - [`market_cap`](PendingTradeSwapTriggerValueBuilder::market_cap)
    /// - [`price`](PendingTradeSwapTriggerValueBuilder::price)
    pub fn build(self) -> Result<PendingTradeSwapTriggerValue, BuildError> {
        Ok(PendingTradeSwapTriggerValue {
            market_cap: self
                .market_cap
                .ok_or_else(|| BuildError::missing_field("market_cap"))?,
            price: self
                .price
                .ok_or_else(|| BuildError::missing_field("price"))?,
        })
    }
}
