pub use crate::prelude::*;

/// Optional partial overrides for a preset buy. Omitted or `null` properties inherit their corresponding values from the selected preset; non-`null` properties replace them.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BuyCorePartial {
    /// Overrides the preset's buy amount. Omit it to keep the preset's own amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<BuyAmount>,
    #[serde(rename = "buyWith")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_with: Option<BuyWith>,
    /// Overrides the preset's buy strategy. Omit it to keep the preset's own strategy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strategy: Option<BuyStrategy>,
}

impl BuyCorePartial {
    pub fn builder() -> BuyCorePartialBuilder {
        <BuyCorePartialBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BuyCorePartialBuilder {
    amount: Option<BuyAmount>,
    buy_with: Option<BuyWith>,
    strategy: Option<BuyStrategy>,
}

impl BuyCorePartialBuilder {
    pub fn amount(mut self, value: BuyAmount) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn buy_with(mut self, value: BuyWith) -> Self {
        self.buy_with = Some(value);
        self
    }

    pub fn strategy(mut self, value: BuyStrategy) -> Self {
        self.strategy = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BuyCorePartial`].
    pub fn build(self) -> Result<BuyCorePartial, BuildError> {
        Ok(BuyCorePartial {
            amount: self.amount,
            buy_with: self.buy_with,
            strategy: self.strategy,
        })
    }
}
