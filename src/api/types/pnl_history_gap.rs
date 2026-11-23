pub use crate::prelude::*;

/// An interval without a valid historical active valuation. Times are ISO 8601.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PnlHistoryGap {
    pub from: String,
    pub to: String,
}

impl PnlHistoryGap {
    pub fn builder() -> PnlHistoryGapBuilder {
        <PnlHistoryGapBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PnlHistoryGapBuilder {
    from: Option<String>,
    to: Option<String>,
}

impl PnlHistoryGapBuilder {
    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PnlHistoryGap`].
    /// This method will fail if any of the following fields are not set:
    /// - [`from`](PnlHistoryGapBuilder::from)
    /// - [`to`](PnlHistoryGapBuilder::to)
    pub fn build(self) -> Result<PnlHistoryGap, BuildError> {
        Ok(PnlHistoryGap {
            from: self.from.ok_or_else(|| BuildError::missing_field("from"))?,
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
        })
    }
}
