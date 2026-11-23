pub use crate::prelude::*;

/// A completed trade with its final status, average closing price, average closing market capitalization, and common trade details.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CompletedTrade {
    #[serde(flatten)]
    pub trade_base_fields: TradeBase,
    /// Market capitalization implied by `avgClosingPrice`.
    #[serde(rename = "avgClosingMcap")]
    pub avg_closing_mcap: CompletedTradeAvgClosingMcap,
    /// Average price received per token across sells.
    #[serde(rename = "avgClosingPrice")]
    pub avg_closing_price: CompletedTradeAvgClosingPrice,
    /// Trade completion status. Always returns `COMPLETED`.
    pub status: CompletedTradeStatus,
}

impl CompletedTrade {
    pub fn builder() -> CompletedTradeBuilder {
        <CompletedTradeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CompletedTradeBuilder {
    trade_base_fields: Option<TradeBase>,
    avg_closing_mcap: Option<CompletedTradeAvgClosingMcap>,
    avg_closing_price: Option<CompletedTradeAvgClosingPrice>,
    status: Option<CompletedTradeStatus>,
}

impl CompletedTradeBuilder {
    pub fn trade_base_fields(mut self, value: TradeBase) -> Self {
        self.trade_base_fields = Some(value);
        self
    }

    pub fn avg_closing_mcap(mut self, value: CompletedTradeAvgClosingMcap) -> Self {
        self.avg_closing_mcap = Some(value);
        self
    }

    pub fn avg_closing_price(mut self, value: CompletedTradeAvgClosingPrice) -> Self {
        self.avg_closing_price = Some(value);
        self
    }

    pub fn status(mut self, value: CompletedTradeStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CompletedTrade`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_base_fields`](CompletedTradeBuilder::trade_base_fields)
    /// - [`avg_closing_mcap`](CompletedTradeBuilder::avg_closing_mcap)
    /// - [`avg_closing_price`](CompletedTradeBuilder::avg_closing_price)
    /// - [`status`](CompletedTradeBuilder::status)
    pub fn build(self) -> Result<CompletedTrade, BuildError> {
        Ok(CompletedTrade {
            trade_base_fields: self
                .trade_base_fields
                .ok_or_else(|| BuildError::missing_field("trade_base_fields"))?,
            avg_closing_mcap: self
                .avg_closing_mcap
                .ok_or_else(|| BuildError::missing_field("avg_closing_mcap"))?,
            avg_closing_price: self
                .avg_closing_price
                .ok_or_else(|| BuildError::missing_field("avg_closing_price"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
