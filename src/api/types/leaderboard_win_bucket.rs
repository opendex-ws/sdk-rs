pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LeaderboardWinBucket {
    #[serde(default)]
    pub count: i64,
    #[serde(default)]
    pub multiplier: i64,
}

impl LeaderboardWinBucket {
    pub fn builder() -> LeaderboardWinBucketBuilder {
        <LeaderboardWinBucketBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LeaderboardWinBucketBuilder {
    count: Option<i64>,
    multiplier: Option<i64>,
}

impl LeaderboardWinBucketBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn multiplier(mut self, value: i64) -> Self {
        self.multiplier = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LeaderboardWinBucket`].
    /// This method will fail if any of the following fields are not set:
    /// - [`count`](LeaderboardWinBucketBuilder::count)
    /// - [`multiplier`](LeaderboardWinBucketBuilder::multiplier)
    pub fn build(self) -> Result<LeaderboardWinBucket, BuildError> {
        Ok(LeaderboardWinBucket {
            count: self
                .count
                .ok_or_else(|| BuildError::missing_field("count"))?,
            multiplier: self
                .multiplier
                .ok_or_else(|| BuildError::missing_field("multiplier"))?,
        })
    }
}
