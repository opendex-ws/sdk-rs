pub use crate::prelude::*;

/// A page of positions from the Polymarket Data API, unchanged.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PolymarketPositionsPage {
    pub data: Vec<PolymarketPosition>,
    pub pagination: PolymarketPositionsPagination,
}

impl PolymarketPositionsPage {
    pub fn builder() -> PolymarketPositionsPageBuilder {
        <PolymarketPositionsPageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketPositionsPageBuilder {
    data: Option<Vec<PolymarketPosition>>,
    pagination: Option<PolymarketPositionsPagination>,
}

impl PolymarketPositionsPageBuilder {
    pub fn data(mut self, value: Vec<PolymarketPosition>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn pagination(mut self, value: PolymarketPositionsPagination) -> Self {
        self.pagination = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PolymarketPositionsPage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](PolymarketPositionsPageBuilder::data)
    /// - [`pagination`](PolymarketPositionsPageBuilder::pagination)
    pub fn build(self) -> Result<PolymarketPositionsPage, BuildError> {
        Ok(PolymarketPositionsPage {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            pagination: self
                .pagination
                .ok_or_else(|| BuildError::missing_field("pagination"))?,
        })
    }
}
