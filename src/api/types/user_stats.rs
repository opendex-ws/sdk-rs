pub use crate::prelude::*;

/// Aggregated trade statistics for supported chains, together with the authenticated user's recent confirmed swaps.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UserStats {
    /// Trade statistics for each chain the user has traded on.
    pub chains: HashMap<String, UserChainStats>,
    /// Up to 50 of the user's confirmed swaps, newest first.
    #[serde(rename = "recentSwaps")]
    pub recent_swaps: Vec<TokenSwapEntry>,
}

impl UserStats {
    pub fn builder() -> UserStatsBuilder {
        <UserStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserStatsBuilder {
    chains: Option<HashMap<String, UserChainStats>>,
    recent_swaps: Option<Vec<TokenSwapEntry>>,
}

impl UserStatsBuilder {
    pub fn chains(mut self, value: HashMap<String, UserChainStats>) -> Self {
        self.chains = Some(value);
        self
    }

    pub fn recent_swaps(mut self, value: Vec<TokenSwapEntry>) -> Self {
        self.recent_swaps = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserStats`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chains`](UserStatsBuilder::chains)
    /// - [`recent_swaps`](UserStatsBuilder::recent_swaps)
    pub fn build(self) -> Result<UserStats, BuildError> {
        Ok(UserStats {
            chains: self
                .chains
                .ok_or_else(|| BuildError::missing_field("chains"))?,
            recent_swaps: self
                .recent_swaps
                .ok_or_else(|| BuildError::missing_field("recent_swaps"))?,
        })
    }
}
