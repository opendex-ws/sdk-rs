pub use crate::prelude::*;

/// A non-paginated snapshot of up to 120 traders for a token, based on trading activity during the preceding 90 days and ordered by descending USD PnL.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenTopTradersSnapshot {
    /// Up to 120 traders from the last 90 days, best PnL first.
    pub traders: Vec<TokenTopTrader>,
}

impl TokenTopTradersSnapshot {
    pub fn builder() -> TokenTopTradersSnapshotBuilder {
        <TokenTopTradersSnapshotBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenTopTradersSnapshotBuilder {
    traders: Option<Vec<TokenTopTrader>>,
}

impl TokenTopTradersSnapshotBuilder {
    pub fn traders(mut self, value: Vec<TokenTopTrader>) -> Self {
        self.traders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenTopTradersSnapshot`].
    /// This method will fail if any of the following fields are not set:
    /// - [`traders`](TokenTopTradersSnapshotBuilder::traders)
    pub fn build(self) -> Result<TokenTopTradersSnapshot, BuildError> {
        Ok(TokenTopTradersSnapshot {
            traders: self
                .traders
                .ok_or_else(|| BuildError::missing_field("traders"))?,
        })
    }
}
