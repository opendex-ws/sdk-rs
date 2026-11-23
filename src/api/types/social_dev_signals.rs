pub use crate::prelude::*;

/// Signals about the wallet that created the token.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SocialDevSignals {
    /// Status the creator holds for this token.
    #[serde(rename = "creatorTokenStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_token_status: Option<String>,
    /// How many tokens the creator has launched from the same Twitter account.
    #[serde(rename = "twitterCreateTokenCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub twitter_create_token_count: Option<i64>,
    /// Handles the creator's Twitter account used before. Empty when it was
    /// never renamed.
    #[serde(rename = "twitterNameChanges")]
    pub twitter_name_changes: Vec<SocialTwitterNameChange>,
}

impl SocialDevSignals {
    pub fn builder() -> SocialDevSignalsBuilder {
        <SocialDevSignalsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SocialDevSignalsBuilder {
    creator_token_status: Option<String>,
    twitter_create_token_count: Option<i64>,
    twitter_name_changes: Option<Vec<SocialTwitterNameChange>>,
}

impl SocialDevSignalsBuilder {
    pub fn creator_token_status(mut self, value: impl Into<String>) -> Self {
        self.creator_token_status = Some(value.into());
        self
    }

    pub fn twitter_create_token_count(mut self, value: i64) -> Self {
        self.twitter_create_token_count = Some(value);
        self
    }

    pub fn twitter_name_changes(mut self, value: Vec<SocialTwitterNameChange>) -> Self {
        self.twitter_name_changes = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SocialDevSignals`].
    /// This method will fail if any of the following fields are not set:
    /// - [`twitter_name_changes`](SocialDevSignalsBuilder::twitter_name_changes)
    pub fn build(self) -> Result<SocialDevSignals, BuildError> {
        Ok(SocialDevSignals {
            creator_token_status: self.creator_token_status,
            twitter_create_token_count: self.twitter_create_token_count,
            twitter_name_changes: self
                .twitter_name_changes
                .ok_or_else(|| BuildError::missing_field("twitter_name_changes"))?,
        })
    }
}
