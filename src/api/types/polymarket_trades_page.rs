pub use crate::prelude::*;

/// A page of fills, newest first.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PolymarketTradesPage {
    /// Cursor for the next page. Null on the last page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    pub trades: Vec<PolymarketTrade>,
}

impl PolymarketTradesPage {
    pub fn builder() -> PolymarketTradesPageBuilder {
        <PolymarketTradesPageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketTradesPageBuilder {
    next_cursor: Option<String>,
    trades: Option<Vec<PolymarketTrade>>,
}

impl PolymarketTradesPageBuilder {
    pub fn next_cursor(mut self, value: impl Into<String>) -> Self {
        self.next_cursor = Some(value.into());
        self
    }

    pub fn trades(mut self, value: Vec<PolymarketTrade>) -> Self {
        self.trades = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PolymarketTradesPage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trades`](PolymarketTradesPageBuilder::trades)
    pub fn build(self) -> Result<PolymarketTradesPage, BuildError> {
        Ok(PolymarketTradesPage {
            next_cursor: self.next_cursor,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
        })
    }
}
