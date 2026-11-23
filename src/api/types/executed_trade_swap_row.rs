pub use crate::prelude::*;

/// A confirmed swap execution record with swap identity, wallet and pair addresses, transaction and venue details, timestamp, confirmed fees, and executed value metrics.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ExecutedTradeSwapRow {
    #[serde(flatten)]
    pub trade_swap_base_fields: TradeSwapBase,
    #[serde(flatten)]
    pub trade_swap_execution_fields: TradeSwapExecution,
    /// Amount, token quantity, price, and market capitalization for the swap.
    pub value: TradeSwapValue,
}

impl ExecutedTradeSwapRow {
    pub fn builder() -> ExecutedTradeSwapRowBuilder {
        <ExecutedTradeSwapRowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ExecutedTradeSwapRowBuilder {
    trade_swap_base_fields: Option<TradeSwapBase>,
    trade_swap_execution_fields: Option<TradeSwapExecution>,
    value: Option<TradeSwapValue>,
}

impl ExecutedTradeSwapRowBuilder {
    pub fn trade_swap_base_fields(mut self, value: TradeSwapBase) -> Self {
        self.trade_swap_base_fields = Some(value);
        self
    }

    pub fn trade_swap_execution_fields(mut self, value: TradeSwapExecution) -> Self {
        self.trade_swap_execution_fields = Some(value);
        self
    }

    pub fn value(mut self, value: TradeSwapValue) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ExecutedTradeSwapRow`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_swap_base_fields`](ExecutedTradeSwapRowBuilder::trade_swap_base_fields)
    /// - [`trade_swap_execution_fields`](ExecutedTradeSwapRowBuilder::trade_swap_execution_fields)
    /// - [`value`](ExecutedTradeSwapRowBuilder::value)
    pub fn build(self) -> Result<ExecutedTradeSwapRow, BuildError> {
        Ok(ExecutedTradeSwapRow {
            trade_swap_base_fields: self
                .trade_swap_base_fields
                .ok_or_else(|| BuildError::missing_field("trade_swap_base_fields"))?,
            trade_swap_execution_fields: self
                .trade_swap_execution_fields
                .ok_or_else(|| BuildError::missing_field("trade_swap_execution_fields"))?,
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
