pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ActiveTradePendingSwapsItemOne {
    #[serde(flatten)]
    pub pending_trade_swap_row_fields: PendingTradeSwapRow,
    pub origin: PendingSellOrigin,
    /// Percentage of the trade's remaining tokens that the pending `SELL` swap will sell, expressed in percentage units (`25.5` means `25.5%`). Values are non-negative and may exceed 100.
    pub pct: Percent,
    /// Identifies this pending swap as a sell. The value is always `SELL`.
    pub side: ActiveTradePendingSwapsItemOneSide,
}

impl ActiveTradePendingSwapsItemOne {
    pub fn builder() -> ActiveTradePendingSwapsItemOneBuilder {
        <ActiveTradePendingSwapsItemOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ActiveTradePendingSwapsItemOneBuilder {
    pending_trade_swap_row_fields: Option<PendingTradeSwapRow>,
    origin: Option<PendingSellOrigin>,
    pct: Option<Percent>,
    side: Option<ActiveTradePendingSwapsItemOneSide>,
}

impl ActiveTradePendingSwapsItemOneBuilder {
    pub fn pending_trade_swap_row_fields(mut self, value: PendingTradeSwapRow) -> Self {
        self.pending_trade_swap_row_fields = Some(value);
        self
    }

    pub fn origin(mut self, value: PendingSellOrigin) -> Self {
        self.origin = Some(value);
        self
    }

    pub fn pct(mut self, value: Percent) -> Self {
        self.pct = Some(value);
        self
    }

    pub fn side(mut self, value: ActiveTradePendingSwapsItemOneSide) -> Self {
        self.side = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ActiveTradePendingSwapsItemOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pending_trade_swap_row_fields`](ActiveTradePendingSwapsItemOneBuilder::pending_trade_swap_row_fields)
    /// - [`origin`](ActiveTradePendingSwapsItemOneBuilder::origin)
    /// - [`pct`](ActiveTradePendingSwapsItemOneBuilder::pct)
    /// - [`side`](ActiveTradePendingSwapsItemOneBuilder::side)
    pub fn build(self) -> Result<ActiveTradePendingSwapsItemOne, BuildError> {
        Ok(ActiveTradePendingSwapsItemOne {
            pending_trade_swap_row_fields: self
                .pending_trade_swap_row_fields
                .ok_or_else(|| BuildError::missing_field("pending_trade_swap_row_fields"))?,
            origin: self
                .origin
                .ok_or_else(|| BuildError::missing_field("origin"))?,
            pct: self.pct.ok_or_else(|| BuildError::missing_field("pct"))?,
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
        })
    }
}
