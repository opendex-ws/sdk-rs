pub use crate::prelude::*;

/// Response of `GET /v2/profiles/{source}/{handle}`.
/// Named for the trader, not just "profile": `user::ProfileResponse` is the
/// social account (username, followers, level) behind `/v2/user/*`. The two are
/// different concepts and must not share a generated schema name, or whichever
/// registers last silently retypes the other's endpoints.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TraderProfileResponse {
    #[serde(flatten)]
    pub profile_identity_fields: ProfileIdentity,
    #[serde(rename = "headlineReceipt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headline_receipt: Option<ProfileReceipt>,
    /// How recently the wallet last swapped.
    #[serde(rename = "lastSwapBucket")]
    pub last_swap_bucket: TraderProfileResponseLastSwapBucket,
    /// Realized PnL through `timeRange`, for the profile chart.
    #[serde(rename = "pnlSparkline")]
    pub pnl_sparkline: TraderPnlSparkline,
    /// Newest post first. Empty when `receipts` is absent.
    #[serde(rename = "receiptItems")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receipt_items: Option<Vec<ProfileReceipt>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receipts: Option<ProfileReceipts>,
    /// Stats over `timeRange`.
    pub stats: TraderPnlStats,
    /// Window `stats` is measured over.
    #[serde(rename = "timeRange")]
    pub time_range: TraderProfileResponseTimeRange,
    /// Up to ten positions ordered by realized PnL, best first.
    #[serde(rename = "topTokens")]
    pub top_tokens: Vec<ProfileTopToken>,
    /// 30 day baseline, independent of `timeRange`.
    #[serde(rename = "totalStats")]
    pub total_stats: TraderPnlStats,
}

impl TraderProfileResponse {
    pub fn builder() -> TraderProfileResponseBuilder {
        <TraderProfileResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderProfileResponseBuilder {
    profile_identity_fields: Option<ProfileIdentity>,
    headline_receipt: Option<ProfileReceipt>,
    last_swap_bucket: Option<TraderProfileResponseLastSwapBucket>,
    pnl_sparkline: Option<TraderPnlSparkline>,
    receipt_items: Option<Vec<ProfileReceipt>>,
    receipts: Option<ProfileReceipts>,
    stats: Option<TraderPnlStats>,
    time_range: Option<TraderProfileResponseTimeRange>,
    top_tokens: Option<Vec<ProfileTopToken>>,
    total_stats: Option<TraderPnlStats>,
}

impl TraderProfileResponseBuilder {
    pub fn profile_identity_fields(mut self, value: ProfileIdentity) -> Self {
        self.profile_identity_fields = Some(value);
        self
    }

    pub fn headline_receipt(mut self, value: ProfileReceipt) -> Self {
        self.headline_receipt = Some(value);
        self
    }

    pub fn last_swap_bucket(mut self, value: TraderProfileResponseLastSwapBucket) -> Self {
        self.last_swap_bucket = Some(value);
        self
    }

    pub fn pnl_sparkline(mut self, value: TraderPnlSparkline) -> Self {
        self.pnl_sparkline = Some(value);
        self
    }

    pub fn receipt_items(mut self, value: Vec<ProfileReceipt>) -> Self {
        self.receipt_items = Some(value);
        self
    }

    pub fn receipts(mut self, value: ProfileReceipts) -> Self {
        self.receipts = Some(value);
        self
    }

    pub fn stats(mut self, value: TraderPnlStats) -> Self {
        self.stats = Some(value);
        self
    }

    pub fn time_range(mut self, value: TraderProfileResponseTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }

    pub fn top_tokens(mut self, value: Vec<ProfileTopToken>) -> Self {
        self.top_tokens = Some(value);
        self
    }

    pub fn total_stats(mut self, value: TraderPnlStats) -> Self {
        self.total_stats = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TraderProfileResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`profile_identity_fields`](TraderProfileResponseBuilder::profile_identity_fields)
    /// - [`last_swap_bucket`](TraderProfileResponseBuilder::last_swap_bucket)
    /// - [`pnl_sparkline`](TraderProfileResponseBuilder::pnl_sparkline)
    /// - [`stats`](TraderProfileResponseBuilder::stats)
    /// - [`time_range`](TraderProfileResponseBuilder::time_range)
    /// - [`top_tokens`](TraderProfileResponseBuilder::top_tokens)
    /// - [`total_stats`](TraderProfileResponseBuilder::total_stats)
    pub fn build(self) -> Result<TraderProfileResponse, BuildError> {
        Ok(TraderProfileResponse {
            profile_identity_fields: self
                .profile_identity_fields
                .ok_or_else(|| BuildError::missing_field("profile_identity_fields"))?,
            headline_receipt: self.headline_receipt,
            last_swap_bucket: self
                .last_swap_bucket
                .ok_or_else(|| BuildError::missing_field("last_swap_bucket"))?,
            pnl_sparkline: self
                .pnl_sparkline
                .ok_or_else(|| BuildError::missing_field("pnl_sparkline"))?,
            receipt_items: self.receipt_items,
            receipts: self.receipts,
            stats: self
                .stats
                .ok_or_else(|| BuildError::missing_field("stats"))?,
            time_range: self
                .time_range
                .ok_or_else(|| BuildError::missing_field("time_range"))?,
            top_tokens: self
                .top_tokens
                .ok_or_else(|| BuildError::missing_field("top_tokens"))?,
            total_stats: self
                .total_stats
                .ok_or_else(|| BuildError::missing_field("total_stats"))?,
        })
    }
}
