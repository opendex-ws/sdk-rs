pub use crate::prelude::*;

/// Profit and loss for the trade, counting tokens still held at their current value. Fees are not deducted; see `totalFees`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradeBasePnl {
    /// Return as a multiple of the amount bought, before fees. `1` is break-even and `2` is double. `0` for a loss.
    pub multiplier: Multiplier,
    /// Profit or loss in native currency, before fees. Active trades count the tokens still held at their current value.
    pub native: DecimalNumber,
    /// Profit or loss as a percentage of the amount bought, before fees. `0` when nothing was bought, and never below `-100`.
    pub pct: ChangePercent,
    /// Profit or loss in USD, before fees. Active trades count the tokens still held at their current value.
    pub usd: DecimalNumber,
}

impl TradeBasePnl {
    pub fn builder() -> TradeBasePnlBuilder {
        <TradeBasePnlBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeBasePnlBuilder {
    multiplier: Option<Multiplier>,
    native: Option<DecimalNumber>,
    pct: Option<ChangePercent>,
    usd: Option<DecimalNumber>,
}

impl TradeBasePnlBuilder {
    pub fn multiplier(mut self, value: Multiplier) -> Self {
        self.multiplier = Some(value);
        self
    }

    pub fn native(mut self, value: DecimalNumber) -> Self {
        self.native = Some(value);
        self
    }

    pub fn pct(mut self, value: ChangePercent) -> Self {
        self.pct = Some(value);
        self
    }

    pub fn usd(mut self, value: DecimalNumber) -> Self {
        self.usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeBasePnl`].
    /// This method will fail if any of the following fields are not set:
    /// - [`multiplier`](TradeBasePnlBuilder::multiplier)
    /// - [`native`](TradeBasePnlBuilder::native)
    /// - [`pct`](TradeBasePnlBuilder::pct)
    /// - [`usd`](TradeBasePnlBuilder::usd)
    pub fn build(self) -> Result<TradeBasePnl, BuildError> {
        Ok(TradeBasePnl {
            multiplier: self
                .multiplier
                .ok_or_else(|| BuildError::missing_field("multiplier"))?,
            native: self
                .native
                .ok_or_else(|| BuildError::missing_field("native"))?,
            pct: self.pct.ok_or_else(|| BuildError::missing_field("pct"))?,
            usd: self.usd.ok_or_else(|| BuildError::missing_field("usd"))?,
        })
    }
}
