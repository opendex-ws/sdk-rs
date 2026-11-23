pub use crate::prelude::*;

/// Total received from confirmed sells, excluding fees, in USD, native currency, and tokens.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradeBaseTotalSold {
    /// Cumulative native/quote-token notional of confirmed SELL swaps, excluding transaction fees.
    pub native: DecimalNumber,
    /// Cumulative quantity of the traded token sold in confirmed SELL swaps, expressed in token units. Token quantities use the traded token's decimals.
    pub tokens: DecimalNumber,
    /// Cumulative USD notional of confirmed SELL swaps, excluding transaction fees.
    pub usd: DecimalNumber,
}

impl TradeBaseTotalSold {
    pub fn builder() -> TradeBaseTotalSoldBuilder {
        <TradeBaseTotalSoldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeBaseTotalSoldBuilder {
    native: Option<DecimalNumber>,
    tokens: Option<DecimalNumber>,
    usd: Option<DecimalNumber>,
}

impl TradeBaseTotalSoldBuilder {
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

    /// Consumes the builder and constructs a [`TradeBaseTotalSold`].
    /// This method will fail if any of the following fields are not set:
    /// - [`native`](TradeBaseTotalSoldBuilder::native)
    /// - [`tokens`](TradeBaseTotalSoldBuilder::tokens)
    /// - [`usd`](TradeBaseTotalSoldBuilder::usd)
    pub fn build(self) -> Result<TradeBaseTotalSold, BuildError> {
        Ok(TradeBaseTotalSold {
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
