pub use crate::prelude::*;

/// Fees paid on the swap.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ChartMarkerUserSwapFees {
    /// Total fee paid on the swap, in native currency.
    pub native: DecimalNumber,
    /// Total fee paid on the swap, in USD.
    pub usd: DecimalNumber,
}

impl ChartMarkerUserSwapFees {
    pub fn builder() -> ChartMarkerUserSwapFeesBuilder {
        <ChartMarkerUserSwapFeesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChartMarkerUserSwapFeesBuilder {
    native: Option<DecimalNumber>,
    usd: Option<DecimalNumber>,
}

impl ChartMarkerUserSwapFeesBuilder {
    pub fn native(mut self, value: DecimalNumber) -> Self {
        self.native = Some(value);
        self
    }

    pub fn usd(mut self, value: DecimalNumber) -> Self {
        self.usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChartMarkerUserSwapFees`].
    /// This method will fail if any of the following fields are not set:
    /// - [`native`](ChartMarkerUserSwapFeesBuilder::native)
    /// - [`usd`](ChartMarkerUserSwapFeesBuilder::usd)
    pub fn build(self) -> Result<ChartMarkerUserSwapFees, BuildError> {
        Ok(ChartMarkerUserSwapFees {
            native: self
                .native
                .ok_or_else(|| BuildError::missing_field("native"))?,
            usd: self.usd.ok_or_else(|| BuildError::missing_field("usd"))?,
        })
    }
}
