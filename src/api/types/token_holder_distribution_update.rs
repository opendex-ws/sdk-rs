pub use crate::prelude::*;

/// Update for one token holder-distribution category, including its token balance and refreshed holder-distribution and holder-count summaries.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenHolderDistributionUpdate {
    /// Holder-distribution category affected by this update: `TOP10`, `SNIPER`, `BUNDLER`, `DEV`, `INSIDER`, or `TRADER`.
    pub bucket: TokenHolderDistributionUpdateBucket,
    /// Token balance for the affected distribution category.
    #[serde(rename = "bucketBalanceToken")]
    #[serde(with = "crate::core::number_serializers")]
    pub bucket_balance_token: f64,
    /// Exact decimal string for `bucketBalanceToken`.
    #[serde(rename = "bucketBalanceTokenStr")]
    pub bucket_balance_token_str: String,
    /// Full holder distribution after this update.
    pub distribution: TokenHolderDistribution,
    /// Updated holder counts and the share of supply each group holds.
    pub holders: TokenMarketHolderInfo,
}

impl TokenHolderDistributionUpdate {
    pub fn builder() -> TokenHolderDistributionUpdateBuilder {
        <TokenHolderDistributionUpdateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenHolderDistributionUpdateBuilder {
    bucket: Option<TokenHolderDistributionUpdateBucket>,
    bucket_balance_token: Option<f64>,
    bucket_balance_token_str: Option<String>,
    distribution: Option<TokenHolderDistribution>,
    holders: Option<TokenMarketHolderInfo>,
}

impl TokenHolderDistributionUpdateBuilder {
    pub fn bucket(mut self, value: TokenHolderDistributionUpdateBucket) -> Self {
        self.bucket = Some(value);
        self
    }

    pub fn bucket_balance_token(mut self, value: f64) -> Self {
        self.bucket_balance_token = Some(value);
        self
    }

    pub fn bucket_balance_token_str(mut self, value: impl Into<String>) -> Self {
        self.bucket_balance_token_str = Some(value.into());
        self
    }

    pub fn distribution(mut self, value: TokenHolderDistribution) -> Self {
        self.distribution = Some(value);
        self
    }

    pub fn holders(mut self, value: TokenMarketHolderInfo) -> Self {
        self.holders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenHolderDistributionUpdate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bucket`](TokenHolderDistributionUpdateBuilder::bucket)
    /// - [`bucket_balance_token`](TokenHolderDistributionUpdateBuilder::bucket_balance_token)
    /// - [`bucket_balance_token_str`](TokenHolderDistributionUpdateBuilder::bucket_balance_token_str)
    /// - [`distribution`](TokenHolderDistributionUpdateBuilder::distribution)
    /// - [`holders`](TokenHolderDistributionUpdateBuilder::holders)
    pub fn build(self) -> Result<TokenHolderDistributionUpdate, BuildError> {
        Ok(TokenHolderDistributionUpdate {
            bucket: self
                .bucket
                .ok_or_else(|| BuildError::missing_field("bucket"))?,
            bucket_balance_token: self
                .bucket_balance_token
                .ok_or_else(|| BuildError::missing_field("bucket_balance_token"))?,
            bucket_balance_token_str: self
                .bucket_balance_token_str
                .ok_or_else(|| BuildError::missing_field("bucket_balance_token_str"))?,
            distribution: self
                .distribution
                .ok_or_else(|| BuildError::missing_field("distribution"))?,
            holders: self
                .holders
                .ok_or_else(|| BuildError::missing_field("holders"))?,
        })
    }
}
