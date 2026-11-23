pub use crate::prelude::*;

/// Settings for a buy order: the amount to spend and the condition under which the purchase executes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BuyCore {
    /// Amount to spend, in native currency or USD depending on `type`. Must be above zero.
    pub amount: BuyCoreAmount,
    /// What the user pays with. Independent of `amount`, which only says how
    /// big the trade is: `amount = USD` still means "size this at $25", and it
    /// can be funded with either currency.
    /// Optional and defaults to `NATIVE`, so existing clients are unaffected.
    #[serde(rename = "buyWith")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_with: Option<BuyCoreBuyWith>,
    /// When to buy: `MARKET` right away, `DIP` after a fall of `dipPct`, or `LIMIT` at `priceUsd`. Defaults to `MARKET`.
    pub strategy: BuyCoreStrategy,
}

impl BuyCore {
    pub fn builder() -> BuyCoreBuilder {
        <BuyCoreBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BuyCoreBuilder {
    amount: Option<BuyCoreAmount>,
    buy_with: Option<BuyCoreBuyWith>,
    strategy: Option<BuyCoreStrategy>,
}

impl BuyCoreBuilder {
    pub fn amount(mut self, value: BuyCoreAmount) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn buy_with(mut self, value: BuyCoreBuyWith) -> Self {
        self.buy_with = Some(value);
        self
    }

    pub fn strategy(mut self, value: BuyCoreStrategy) -> Self {
        self.strategy = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BuyCore`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](BuyCoreBuilder::amount)
    /// - [`strategy`](BuyCoreBuilder::strategy)
    pub fn build(self) -> Result<BuyCore, BuildError> {
        Ok(BuyCore {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            buy_with: self.buy_with,
            strategy: self
                .strategy
                .ok_or_else(|| BuildError::missing_field("strategy"))?,
        })
    }
}
