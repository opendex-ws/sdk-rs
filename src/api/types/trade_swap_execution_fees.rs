pub use crate::prelude::*;

/// Transaction fee paid for the swap, in native currency and USD.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradeSwapExecutionFees {
    /// Confirmed swap transaction fee in units of the chain’s native asset, represented with 12 decimal places.
    pub native: DecimalNumber,
    /// Network fee for the swap, in USD, converted at the price stored with the swap. A swap missing that price fails to load.
    pub usd: DecimalNumber,
}

impl TradeSwapExecutionFees {
    pub fn builder() -> TradeSwapExecutionFeesBuilder {
        <TradeSwapExecutionFeesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeSwapExecutionFeesBuilder {
    native: Option<DecimalNumber>,
    usd: Option<DecimalNumber>,
}

impl TradeSwapExecutionFeesBuilder {
    pub fn native(mut self, value: DecimalNumber) -> Self {
        self.native = Some(value);
        self
    }

    pub fn usd(mut self, value: DecimalNumber) -> Self {
        self.usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeSwapExecutionFees`].
    /// This method will fail if any of the following fields are not set:
    /// - [`native`](TradeSwapExecutionFeesBuilder::native)
    /// - [`usd`](TradeSwapExecutionFeesBuilder::usd)
    pub fn build(self) -> Result<TradeSwapExecutionFees, BuildError> {
        Ok(TradeSwapExecutionFees {
            native: self
                .native
                .ok_or_else(|| BuildError::missing_field("native"))?,
            usd: self.usd.ok_or_else(|| BuildError::missing_field("usd"))?,
        })
    }
}
