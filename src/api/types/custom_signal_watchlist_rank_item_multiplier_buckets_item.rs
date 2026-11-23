pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CustomSignalWatchlistRankItemMultiplierBucketsItem {
    pub count: i64,
    pub tier: String,
}

impl CustomSignalWatchlistRankItemMultiplierBucketsItem {
    pub fn builder() -> CustomSignalWatchlistRankItemMultiplierBucketsItemBuilder {
        <CustomSignalWatchlistRankItemMultiplierBucketsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalWatchlistRankItemMultiplierBucketsItemBuilder {
    count: Option<i64>,
    tier: Option<String>,
}

impl CustomSignalWatchlistRankItemMultiplierBucketsItemBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn tier(mut self, value: impl Into<String>) -> Self {
        self.tier = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalWatchlistRankItemMultiplierBucketsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`count`](CustomSignalWatchlistRankItemMultiplierBucketsItemBuilder::count)
    /// - [`tier`](CustomSignalWatchlistRankItemMultiplierBucketsItemBuilder::tier)
    pub fn build(self) -> Result<CustomSignalWatchlistRankItemMultiplierBucketsItem, BuildError> {
        Ok(CustomSignalWatchlistRankItemMultiplierBucketsItem {
            count: self
                .count
                .ok_or_else(|| BuildError::missing_field("count"))?,
            tier: self.tier.ok_or_else(|| BuildError::missing_field("tier"))?,
        })
    }
}
