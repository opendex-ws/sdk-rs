pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PendingBuyCore {
    pub amount: PendingBuyCoreAmount,
    /// The currency the user funds a trade with.
    ///
    /// Defaults to `Native` so every existing client keeps paying with the chain
    /// peg. `Fiat` is only supported on chains with a known USD stablecoin.
    #[serde(rename = "buyWith")]
    pub buy_with: PendingBuyCoreBuyWith,
    pub strategy: PendingBuyStrategy,
}

impl PendingBuyCore {
    pub fn builder() -> PendingBuyCoreBuilder {
        <PendingBuyCoreBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PendingBuyCoreBuilder {
    amount: Option<PendingBuyCoreAmount>,
    buy_with: Option<PendingBuyCoreBuyWith>,
    strategy: Option<PendingBuyStrategy>,
}

impl PendingBuyCoreBuilder {
    pub fn amount(mut self, value: PendingBuyCoreAmount) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn buy_with(mut self, value: PendingBuyCoreBuyWith) -> Self {
        self.buy_with = Some(value);
        self
    }

    pub fn strategy(mut self, value: PendingBuyStrategy) -> Self {
        self.strategy = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PendingBuyCore`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](PendingBuyCoreBuilder::amount)
    /// - [`buy_with`](PendingBuyCoreBuilder::buy_with)
    /// - [`strategy`](PendingBuyCoreBuilder::strategy)
    pub fn build(self) -> Result<PendingBuyCore, BuildError> {
        Ok(PendingBuyCore {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            buy_with: self
                .buy_with
                .ok_or_else(|| BuildError::missing_field("buy_with"))?,
            strategy: self
                .strategy
                .ok_or_else(|| BuildError::missing_field("strategy"))?,
        })
    }
}
