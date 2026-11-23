pub use crate::prelude::*;

/// Total spent on confirmed buys, excluding fees, in USD, native currency, and tokens.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradeBaseTotalBought {
    /// Total amount spent on confirmed BUY swaps in the chain’s native currency, excluding fees. The value can have up to 12 fractional digits.
    pub native: DecimalNumber,
    /// Cumulative quantity of tokens acquired in confirmed BUY swaps, expressed in whole-token units with a two-decimal scale.
    pub tokens: DecimalNumber,
    /// Cumulative USD value of confirmed BUY swaps, excluding transaction fees.
    pub usd: DecimalNumber,
}

impl TradeBaseTotalBought {
    pub fn builder() -> TradeBaseTotalBoughtBuilder {
        <TradeBaseTotalBoughtBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeBaseTotalBoughtBuilder {
    native: Option<DecimalNumber>,
    tokens: Option<DecimalNumber>,
    usd: Option<DecimalNumber>,
}

impl TradeBaseTotalBoughtBuilder {
    pub fn native(mut self, value: DecimalNumber) -> Self {
        self.native = Some(value);
        self
    }

    pub fn tokens(mut self, value: DecimalNumber) -> Self {
        self.tokens = Some(value);
        self
    }

    pub fn usd(mut self, value: DecimalNumber) -> Self {
        self.usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeBaseTotalBought`].
    /// This method will fail if any of the following fields are not set:
    /// - [`native`](TradeBaseTotalBoughtBuilder::native)
    /// - [`tokens`](TradeBaseTotalBoughtBuilder::tokens)
    /// - [`usd`](TradeBaseTotalBoughtBuilder::usd)
    pub fn build(self) -> Result<TradeBaseTotalBought, BuildError> {
        Ok(TradeBaseTotalBought {
            native: self
                .native
                .ok_or_else(|| BuildError::missing_field("native"))?,
            tokens: self
                .tokens
                .ok_or_else(|| BuildError::missing_field("tokens"))?,
            usd: self.usd.ok_or_else(|| BuildError::missing_field("usd"))?,
        })
    }
}
