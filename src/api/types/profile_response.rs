pub use crate::prelude::*;

/// Public profile summary with identity, follow relationships, trading totals, performance statistics, and recent profit history.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProfileResponse {
    /// Number of active users this profile has referred.
    #[serde(rename = "affiliateCount")]
    pub affiliate_count: i64,
    /// Best multiplier the user reached on each of the last 365 days.
    #[serde(rename = "dailyMaxMultipliers")]
    pub daily_max_multipliers: Vec<DailyMaxMultiplier>,
    /// Number of users who follow this profile.
    #[serde(rename = "followerCount")]
    pub follower_count: i64,
    /// Number of profiles this user follows.
    #[serde(rename = "followingCount")]
    pub following_count: i64,
    /// Whether the user has a username set.
    #[serde(rename = "hasUsername")]
    pub has_username: bool,
    /// UUID of the user.
    pub id: String,
    /// Whether this profile follows the authenticated user. Always `false` on your own profile.
    #[serde(rename = "isFollowedBy")]
    pub is_followed_by: bool,
    /// Whether the authenticated user follows this profile. Always `false` on your own profile.
    #[serde(rename = "isFollowing")]
    pub is_following: bool,
    /// User level, derived from `totalWageredUsd`. The lowest level is 1.
    #[serde(with = "crate::core::number_serializers")]
    pub level: f64,
    /// Number of the user's closed trades that did not make a profit.
    pub losses: i64,
    /// Identifier of the user's profile photo. Fetch the image from `/v2/avatar/{photoId}`.
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
    /// Cumulative realized profit in USD, one point per day for the last 30 days.
    #[serde(rename = "profitChart")]
    pub profit_chart: Vec<ProfitChartPoint>,
    /// Rank within the user's organization, best realized PnL first. `0` means the user has no closed trades and is unranked.
    pub rank: i64,
    /// Total profit or loss for the profile, in USD. Negative means a loss.
    #[serde(rename = "totalPnlUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub total_pnl_usd: f64,
    /// Exact decimal string for `totalPnlUsd`.
    #[serde(rename = "totalPnlUsdStr")]
    pub total_pnl_usd_str: String,
    /// Number of closed trades for the user's wallets in this organization.
    #[serde(rename = "totalTrades")]
    pub total_trades: i64,
    /// Total amount wagered across the user's closed trades, in USD.
    #[serde(rename = "totalWageredUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub total_wagered_usd: f64,
    /// Exact decimal string for `totalWageredUsd`.
    #[serde(rename = "totalWageredUsdStr")]
    pub total_wagered_usd_str: String,
    /// Public username of the user, or `UNKNOWN` when none is set.
    pub username: String,
    /// Share of the user's closed trades that were wins.
    #[serde(rename = "winRatePct")]
    #[serde(with = "crate::core::number_serializers")]
    pub win_rate_pct: f64,
    /// Number of the user's closed trades that made a profit.
    pub wins: i64,
}

impl ProfileResponse {
    pub fn builder() -> ProfileResponseBuilder {
        <ProfileResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileResponseBuilder {
    affiliate_count: Option<i64>,
    daily_max_multipliers: Option<Vec<DailyMaxMultiplier>>,
    follower_count: Option<i64>,
    following_count: Option<i64>,
    has_username: Option<bool>,
    id: Option<String>,
    is_followed_by: Option<bool>,
    is_following: Option<bool>,
    level: Option<f64>,
    losses: Option<i64>,
    photo_id: Option<String>,
    profit_chart: Option<Vec<ProfitChartPoint>>,
    rank: Option<i64>,
    total_pnl_usd: Option<f64>,
    total_pnl_usd_str: Option<String>,
    total_trades: Option<i64>,
    total_wagered_usd: Option<f64>,
    total_wagered_usd_str: Option<String>,
    username: Option<String>,
    win_rate_pct: Option<f64>,
    wins: Option<i64>,
}

impl ProfileResponseBuilder {
    pub fn affiliate_count(mut self, value: i64) -> Self {
        self.affiliate_count = Some(value);
        self
    }

    pub fn daily_max_multipliers(mut self, value: Vec<DailyMaxMultiplier>) -> Self {
        self.daily_max_multipliers = Some(value);
        self
    }

    pub fn follower_count(mut self, value: i64) -> Self {
        self.follower_count = Some(value);
        self
    }

    pub fn following_count(mut self, value: i64) -> Self {
        self.following_count = Some(value);
        self
    }

    pub fn has_username(mut self, value: bool) -> Self {
        self.has_username = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn is_followed_by(mut self, value: bool) -> Self {
        self.is_followed_by = Some(value);
        self
    }

    pub fn is_following(mut self, value: bool) -> Self {
        self.is_following = Some(value);
        self
    }

    pub fn level(mut self, value: f64) -> Self {
        self.level = Some(value);
        self
    }

    pub fn losses(mut self, value: i64) -> Self {
        self.losses = Some(value);
        self
    }

    pub fn photo_id(mut self, value: impl Into<String>) -> Self {
        self.photo_id = Some(value.into());
        self
    }

    pub fn profit_chart(mut self, value: Vec<ProfitChartPoint>) -> Self {
        self.profit_chart = Some(value);
        self
    }

    pub fn rank(mut self, value: i64) -> Self {
        self.rank = Some(value);
        self
    }

    pub fn total_pnl_usd(mut self, value: f64) -> Self {
        self.total_pnl_usd = Some(value);
        self
    }

    pub fn total_pnl_usd_str(mut self, value: impl Into<String>) -> Self {
        self.total_pnl_usd_str = Some(value.into());
        self
    }

    pub fn total_trades(mut self, value: i64) -> Self {
        self.total_trades = Some(value);
        self
    }

    pub fn total_wagered_usd(mut self, value: f64) -> Self {
        self.total_wagered_usd = Some(value);
        self
    }

    pub fn total_wagered_usd_str(mut self, value: impl Into<String>) -> Self {
        self.total_wagered_usd_str = Some(value.into());
        self
    }

    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    pub fn win_rate_pct(mut self, value: f64) -> Self {
        self.win_rate_pct = Some(value);
        self
    }

    pub fn wins(mut self, value: i64) -> Self {
        self.wins = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affiliate_count`](ProfileResponseBuilder::affiliate_count)
    /// - [`daily_max_multipliers`](ProfileResponseBuilder::daily_max_multipliers)
    /// - [`follower_count`](ProfileResponseBuilder::follower_count)
    /// - [`following_count`](ProfileResponseBuilder::following_count)
    /// - [`has_username`](ProfileResponseBuilder::has_username)
    /// - [`id`](ProfileResponseBuilder::id)
    /// - [`is_followed_by`](ProfileResponseBuilder::is_followed_by)
    /// - [`is_following`](ProfileResponseBuilder::is_following)
    /// - [`level`](ProfileResponseBuilder::level)
    /// - [`losses`](ProfileResponseBuilder::losses)
    /// - [`profit_chart`](ProfileResponseBuilder::profit_chart)
    /// - [`rank`](ProfileResponseBuilder::rank)
    /// - [`total_pnl_usd`](ProfileResponseBuilder::total_pnl_usd)
    /// - [`total_pnl_usd_str`](ProfileResponseBuilder::total_pnl_usd_str)
    /// - [`total_trades`](ProfileResponseBuilder::total_trades)
    /// - [`total_wagered_usd`](ProfileResponseBuilder::total_wagered_usd)
    /// - [`total_wagered_usd_str`](ProfileResponseBuilder::total_wagered_usd_str)
    /// - [`username`](ProfileResponseBuilder::username)
    /// - [`win_rate_pct`](ProfileResponseBuilder::win_rate_pct)
    /// - [`wins`](ProfileResponseBuilder::wins)
    pub fn build(self) -> Result<ProfileResponse, BuildError> {
        Ok(ProfileResponse {
            affiliate_count: self
                .affiliate_count
                .ok_or_else(|| BuildError::missing_field("affiliate_count"))?,
            daily_max_multipliers: self
                .daily_max_multipliers
                .ok_or_else(|| BuildError::missing_field("daily_max_multipliers"))?,
            follower_count: self
                .follower_count
                .ok_or_else(|| BuildError::missing_field("follower_count"))?,
            following_count: self
                .following_count
                .ok_or_else(|| BuildError::missing_field("following_count"))?,
            has_username: self
                .has_username
                .ok_or_else(|| BuildError::missing_field("has_username"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            is_followed_by: self
                .is_followed_by
                .ok_or_else(|| BuildError::missing_field("is_followed_by"))?,
            is_following: self
                .is_following
                .ok_or_else(|| BuildError::missing_field("is_following"))?,
            level: self
                .level
                .ok_or_else(|| BuildError::missing_field("level"))?,
            losses: self
                .losses
                .ok_or_else(|| BuildError::missing_field("losses"))?,
            photo_id: self.photo_id,
            profit_chart: self
                .profit_chart
                .ok_or_else(|| BuildError::missing_field("profit_chart"))?,
            rank: self.rank.ok_or_else(|| BuildError::missing_field("rank"))?,
            total_pnl_usd: self
                .total_pnl_usd
                .ok_or_else(|| BuildError::missing_field("total_pnl_usd"))?,
            total_pnl_usd_str: self
                .total_pnl_usd_str
                .ok_or_else(|| BuildError::missing_field("total_pnl_usd_str"))?,
            total_trades: self
                .total_trades
                .ok_or_else(|| BuildError::missing_field("total_trades"))?,
            total_wagered_usd: self
                .total_wagered_usd
                .ok_or_else(|| BuildError::missing_field("total_wagered_usd"))?,
            total_wagered_usd_str: self
                .total_wagered_usd_str
                .ok_or_else(|| BuildError::missing_field("total_wagered_usd_str"))?,
            username: self
                .username
                .ok_or_else(|| BuildError::missing_field("username"))?,
            win_rate_pct: self
                .win_rate_pct
                .ok_or_else(|| BuildError::missing_field("win_rate_pct"))?,
            wins: self.wins.ok_or_else(|| BuildError::missing_field("wins"))?,
        })
    }
}
