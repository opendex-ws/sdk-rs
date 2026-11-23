pub use crate::prelude::*;

/// Point-in-time snapshot of token holders, holder counts, and aggregate holder-category distribution.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenHoldersSnapshot {
    /// Share of supply held by each holder category.
    pub distribution: TokenHolderDistribution,
    /// Number of wallets holding the token.
    #[serde(rename = "holderCount")]
    pub holder_count: i64,
    /// One record per holder, with balance, USD value, share of supply, and category.
    pub holders: Vec<TokenHolder>,
    /// Number of wallets that have ever held the token, including those that no longer do.
    #[serde(rename = "uniqueHolderCount")]
    pub unique_holder_count: i64,
}

impl TokenHoldersSnapshot {
    pub fn builder() -> TokenHoldersSnapshotBuilder {
        <TokenHoldersSnapshotBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenHoldersSnapshotBuilder {
    distribution: Option<TokenHolderDistribution>,
    holder_count: Option<i64>,
    holders: Option<Vec<TokenHolder>>,
    unique_holder_count: Option<i64>,
}

impl TokenHoldersSnapshotBuilder {
    pub fn distribution(mut self, value: TokenHolderDistribution) -> Self {
        self.distribution = Some(value);
        self
    }

    pub fn holder_count(mut self, value: i64) -> Self {
        self.holder_count = Some(value);
        self
    }

    pub fn holders(mut self, value: Vec<TokenHolder>) -> Self {
        self.holders = Some(value);
        self
    }

    pub fn unique_holder_count(mut self, value: i64) -> Self {
        self.unique_holder_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenHoldersSnapshot`].
    /// This method will fail if any of the following fields are not set:
    /// - [`distribution`](TokenHoldersSnapshotBuilder::distribution)
    /// - [`holder_count`](TokenHoldersSnapshotBuilder::holder_count)
    /// - [`holders`](TokenHoldersSnapshotBuilder::holders)
    /// - [`unique_holder_count`](TokenHoldersSnapshotBuilder::unique_holder_count)
    pub fn build(self) -> Result<TokenHoldersSnapshot, BuildError> {
        Ok(TokenHoldersSnapshot {
            distribution: self
                .distribution
                .ok_or_else(|| BuildError::missing_field("distribution"))?,
            holder_count: self
                .holder_count
                .ok_or_else(|| BuildError::missing_field("holder_count"))?,
            holders: self
                .holders
                .ok_or_else(|| BuildError::missing_field("holders"))?,
            unique_holder_count: self
                .unique_holder_count
                .ok_or_else(|| BuildError::missing_field("unique_holder_count"))?,
        })
    }
}
