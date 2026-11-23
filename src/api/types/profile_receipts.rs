pub use crate::prelude::*;

/// Receipts summary. Trust score is `0..=100`:
/// `40 * winRate + 30 * honestHoldRate + 20 * min(thesesCount, 10) / 10 +
/// 10 * verified`. `honestHoldRate` is over bought theses that were not sold
/// within 24h and are not `STAGED_HOLD`. Staged holds stay in `boughtCount`
/// but give zero hold points. Zero theses gives zero.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProfileReceipts {
    /// Best realized PnL percent among bought theses.
    ///
    /// rounded public-unit number token for this relative field.
    #[serde(rename = "bestCallPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub best_call_percent: Option<f64>,
    /// Theses whose token the author bought.
    #[serde(rename = "boughtCount")]
    pub bought_count: i64,
    /// Share of bought theses still held 24h after the post, excluding staged
    /// holds.
    ///
    /// rounded public-unit number token for this relative field.
    #[serde(rename = "heldAfterPostPercent")]
    #[serde(with = "crate::core::number_serializers")]
    pub held_after_post_percent: f64,
    /// Share of bought theses sold within 24h of the post.
    ///
    /// rounded public-unit number token for this relative field.
    #[serde(rename = "soldWithin24hPercent")]
    #[serde(with = "crate::core::number_serializers")]
    pub sold_within24h_percent: f64,
    /// Bought theses stamped `STAGED_HOLD`.
    #[serde(rename = "stagedHoldCount")]
    pub staged_hold_count: i64,
    /// Theses in the window (last 30 days).
    #[serde(rename = "thesesCount")]
    pub theses_count: i64,
    /// Composite `0..=100`, see the struct description for the weights.
    #[serde(rename = "trustScore")]
    pub trust_score: i64,
    /// Worst realized PnL percent among bought theses.
    ///
    /// rounded public-unit number token for this relative field.
    #[serde(rename = "worstCallPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub worst_call_percent: Option<f64>,
}

impl ProfileReceipts {
    pub fn builder() -> ProfileReceiptsBuilder {
        <ProfileReceiptsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileReceiptsBuilder {
    best_call_percent: Option<f64>,
    bought_count: Option<i64>,
    held_after_post_percent: Option<f64>,
    sold_within24h_percent: Option<f64>,
    staged_hold_count: Option<i64>,
    theses_count: Option<i64>,
    trust_score: Option<i64>,
    worst_call_percent: Option<f64>,
}

impl ProfileReceiptsBuilder {
    pub fn best_call_percent(mut self, value: f64) -> Self {
        self.best_call_percent = Some(value);
        self
    }

    pub fn bought_count(mut self, value: i64) -> Self {
        self.bought_count = Some(value);
        self
    }

    pub fn held_after_post_percent(mut self, value: f64) -> Self {
        self.held_after_post_percent = Some(value);
        self
    }

    pub fn sold_within24h_percent(mut self, value: f64) -> Self {
        self.sold_within24h_percent = Some(value);
        self
    }

    pub fn staged_hold_count(mut self, value: i64) -> Self {
        self.staged_hold_count = Some(value);
        self
    }

    pub fn theses_count(mut self, value: i64) -> Self {
        self.theses_count = Some(value);
        self
    }

    pub fn trust_score(mut self, value: i64) -> Self {
        self.trust_score = Some(value);
        self
    }

    pub fn worst_call_percent(mut self, value: f64) -> Self {
        self.worst_call_percent = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileReceipts`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bought_count`](ProfileReceiptsBuilder::bought_count)
    /// - [`held_after_post_percent`](ProfileReceiptsBuilder::held_after_post_percent)
    /// - [`sold_within24h_percent`](ProfileReceiptsBuilder::sold_within24h_percent)
    /// - [`staged_hold_count`](ProfileReceiptsBuilder::staged_hold_count)
    /// - [`theses_count`](ProfileReceiptsBuilder::theses_count)
    /// - [`trust_score`](ProfileReceiptsBuilder::trust_score)
    pub fn build(self) -> Result<ProfileReceipts, BuildError> {
        Ok(ProfileReceipts {
            best_call_percent: self.best_call_percent,
            bought_count: self
                .bought_count
                .ok_or_else(|| BuildError::missing_field("bought_count"))?,
            held_after_post_percent: self
                .held_after_post_percent
                .ok_or_else(|| BuildError::missing_field("held_after_post_percent"))?,
            sold_within24h_percent: self
                .sold_within24h_percent
                .ok_or_else(|| BuildError::missing_field("sold_within24h_percent"))?,
            staged_hold_count: self
                .staged_hold_count
                .ok_or_else(|| BuildError::missing_field("staged_hold_count"))?,
            theses_count: self
                .theses_count
                .ok_or_else(|| BuildError::missing_field("theses_count"))?,
            trust_score: self
                .trust_score
                .ok_or_else(|| BuildError::missing_field("trust_score"))?,
            worst_call_percent: self.worst_call_percent,
        })
    }
}
