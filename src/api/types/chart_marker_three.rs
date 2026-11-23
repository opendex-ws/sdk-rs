pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChartMarkerThree {
    #[serde(flatten)]
    pub watchlist_call_item_fields: WatchlistCallItem,
    pub kind: ChartMarkerThreeKind,
}

impl ChartMarkerThree {
    pub fn builder() -> ChartMarkerThreeBuilder {
        <ChartMarkerThreeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChartMarkerThreeBuilder {
    watchlist_call_item_fields: Option<WatchlistCallItem>,
    kind: Option<ChartMarkerThreeKind>,
}

impl ChartMarkerThreeBuilder {
    pub fn watchlist_call_item_fields(mut self, value: WatchlistCallItem) -> Self {
        self.watchlist_call_item_fields = Some(value);
        self
    }

    pub fn kind(mut self, value: ChartMarkerThreeKind) -> Self {
        self.kind = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChartMarkerThree`].
    /// This method will fail if any of the following fields are not set:
    /// - [`watchlist_call_item_fields`](ChartMarkerThreeBuilder::watchlist_call_item_fields)
    /// - [`kind`](ChartMarkerThreeBuilder::kind)
    pub fn build(self) -> Result<ChartMarkerThree, BuildError> {
        Ok(ChartMarkerThree {
            watchlist_call_item_fields: self
                .watchlist_call_item_fields
                .ok_or_else(|| BuildError::missing_field("watchlist_call_item_fields"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
        })
    }
}
