pub use crate::prelude::*;

/// Public assessment, including the absence of a pool observation. A missing
/// review has no evidence stamp and cannot borrow a token's launch evidence.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TokenMarketLiveSnapshotPoolAssessment {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component: Option<ComponentIdentity>,
    #[serde(rename = "hookPresence")]
    pub hook_presence: PoolHookPresence,
    #[serde(rename = "identityVerified")]
    pub identity_verified: bool,
    pub pool: PoolIdentity,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<PoolReviewReason>,
    #[serde(rename = "reviewSource")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_source: Option<String>,
    #[serde(rename = "reviewState")]
    pub review_state: PoolReviewState,
    #[serde(rename = "reviewVersion")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_version: Option<i64>,
    #[serde(rename = "reviewedIdentity")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reviewed_identity: Option<ComponentIdentity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stamp: Option<EvidenceStamp>,
}

impl TokenMarketLiveSnapshotPoolAssessment {
    pub fn builder() -> TokenMarketLiveSnapshotPoolAssessmentBuilder {
        <TokenMarketLiveSnapshotPoolAssessmentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketLiveSnapshotPoolAssessmentBuilder {
    component: Option<ComponentIdentity>,
    hook_presence: Option<PoolHookPresence>,
    identity_verified: Option<bool>,
    pool: Option<PoolIdentity>,
    reason: Option<PoolReviewReason>,
    review_source: Option<String>,
    review_state: Option<PoolReviewState>,
    review_version: Option<i64>,
    reviewed_identity: Option<ComponentIdentity>,
    stamp: Option<EvidenceStamp>,
}

impl TokenMarketLiveSnapshotPoolAssessmentBuilder {
    pub fn component(mut self, value: ComponentIdentity) -> Self {
        self.component = Some(value);
        self
    }

    pub fn hook_presence(mut self, value: PoolHookPresence) -> Self {
        self.hook_presence = Some(value);
        self
    }

    pub fn identity_verified(mut self, value: bool) -> Self {
        self.identity_verified = Some(value);
        self
    }

    pub fn pool(mut self, value: PoolIdentity) -> Self {
        self.pool = Some(value);
        self
    }

    pub fn reason(mut self, value: PoolReviewReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn review_source(mut self, value: impl Into<String>) -> Self {
        self.review_source = Some(value.into());
        self
    }

    pub fn review_state(mut self, value: PoolReviewState) -> Self {
        self.review_state = Some(value);
        self
    }

    pub fn review_version(mut self, value: i64) -> Self {
        self.review_version = Some(value);
        self
    }

    pub fn reviewed_identity(mut self, value: ComponentIdentity) -> Self {
        self.reviewed_identity = Some(value);
        self
    }

    pub fn stamp(mut self, value: EvidenceStamp) -> Self {
        self.stamp = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketLiveSnapshotPoolAssessment`].
    /// This method will fail if any of the following fields are not set:
    /// - [`hook_presence`](TokenMarketLiveSnapshotPoolAssessmentBuilder::hook_presence)
    /// - [`identity_verified`](TokenMarketLiveSnapshotPoolAssessmentBuilder::identity_verified)
    /// - [`pool`](TokenMarketLiveSnapshotPoolAssessmentBuilder::pool)
    /// - [`review_state`](TokenMarketLiveSnapshotPoolAssessmentBuilder::review_state)
    pub fn build(self) -> Result<TokenMarketLiveSnapshotPoolAssessment, BuildError> {
        Ok(TokenMarketLiveSnapshotPoolAssessment {
            component: self.component,
            hook_presence: self
                .hook_presence
                .ok_or_else(|| BuildError::missing_field("hook_presence"))?,
            identity_verified: self
                .identity_verified
                .ok_or_else(|| BuildError::missing_field("identity_verified"))?,
            pool: self.pool.ok_or_else(|| BuildError::missing_field("pool"))?,
            reason: self.reason,
            review_source: self.review_source,
            review_state: self
                .review_state
                .ok_or_else(|| BuildError::missing_field("review_state"))?,
            review_version: self.review_version,
            reviewed_identity: self.reviewed_identity,
            stamp: self.stamp,
        })
    }
}
