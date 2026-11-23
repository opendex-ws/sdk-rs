pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WatchlistRankItemBaseMultiplierBucketsItem {
    /// Number of calls assigned to the enclosing multiplier tier.
    pub count: i64,
    /// Multiplier tier label. The full set, always present in this order: `100x`, `50x`, `25x`, `15x`, `10x`, `5x`, `2x`, `<2x`. A winning call lands in the highest tier its since-call high reached; the `<2x` tier equals the source’s `losses`.
    pub tier: String,
}

impl WatchlistRankItemBaseMultiplierBucketsItem {
    pub fn builder() -> WatchlistRankItemBaseMultiplierBucketsItemBuilder {
        <WatchlistRankItemBaseMultiplierBucketsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistRankItemBaseMultiplierBucketsItemBuilder {
    count: Option<i64>,
    tier: Option<String>,
}

impl WatchlistRankItemBaseMultiplierBucketsItemBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn tier(mut self, value: impl Into<String>) -> Self {
        self.tier = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WatchlistRankItemBaseMultiplierBucketsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`count`](WatchlistRankItemBaseMultiplierBucketsItemBuilder::count)
    /// - [`tier`](WatchlistRankItemBaseMultiplierBucketsItemBuilder::tier)
    pub fn build(self) -> Result<WatchlistRankItemBaseMultiplierBucketsItem, BuildError> {
        Ok(WatchlistRankItemBaseMultiplierBucketsItem {
            count: self
                .count
                .ok_or_else(|| BuildError::missing_field("count"))?,
            tier: self.tier.ok_or_else(|| BuildError::missing_field("tier"))?,
        })
    }
}
