pub use crate::prelude::*;

/// Detailed PnL response for one trader and token over the selected time range, combining the trader snapshot with the token’s position and PnL metrics.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TraderTokenPnlDetailResponse {
    #[serde(flatten)]
    pub trader_token_pnl_snapshot_fields: TraderTokenPnlSnapshot,
    /// PnL and position detail for the requested token.
    pub item: TraderTokenPnlItem,
}

impl TraderTokenPnlDetailResponse {
    pub fn builder() -> TraderTokenPnlDetailResponseBuilder {
        <TraderTokenPnlDetailResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderTokenPnlDetailResponseBuilder {
    trader_token_pnl_snapshot_fields: Option<TraderTokenPnlSnapshot>,
    item: Option<TraderTokenPnlItem>,
}

impl TraderTokenPnlDetailResponseBuilder {
    pub fn trader_token_pnl_snapshot_fields(mut self, value: TraderTokenPnlSnapshot) -> Self {
        self.trader_token_pnl_snapshot_fields = Some(value);
        self
    }

    pub fn item(mut self, value: TraderTokenPnlItem) -> Self {
        self.item = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TraderTokenPnlDetailResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trader_token_pnl_snapshot_fields`](TraderTokenPnlDetailResponseBuilder::trader_token_pnl_snapshot_fields)
    /// - [`item`](TraderTokenPnlDetailResponseBuilder::item)
    pub fn build(self) -> Result<TraderTokenPnlDetailResponse, BuildError> {
        Ok(TraderTokenPnlDetailResponse {
            trader_token_pnl_snapshot_fields: self
                .trader_token_pnl_snapshot_fields
                .ok_or_else(|| BuildError::missing_field("trader_token_pnl_snapshot_fields"))?,
            item: self.item.ok_or_else(|| BuildError::missing_field("item"))?,
        })
    }
}
