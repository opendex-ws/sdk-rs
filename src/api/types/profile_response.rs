pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProfileResponse {
    #[serde(rename = "affiliateCount")]
    #[serde(default)]
    pub affiliate_count: i64,
    #[serde(rename = "dailyMaxMultipliers")]
    #[serde(default)]
    pub daily_max_multipliers: Vec<DailyMaxMultiplier>,
    #[serde(rename = "followerCount")]
    #[serde(default)]
    pub follower_count: i64,
    #[serde(rename = "followingCount")]
    #[serde(default)]
    pub following_count: i64,
    #[serde(rename = "hasUsername")]
    #[serde(default)]
    pub has_username: bool,
    #[serde(default)]
    pub id: String,
    #[serde(rename = "isFollowedBy")]
    #[serde(default)]
    pub is_followed_by: bool,
    #[serde(rename = "isFollowing")]
    #[serde(default)]
    pub is_following: bool,
    #[serde(default)]
    pub level: StringEncodedDecimal,
    #[serde(default)]
    pub losses: i64,
    #[serde(rename = "mostProfitableList")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub most_profitable_list: Option<MostProfitableList>,
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
    #[serde(default)]
    pub rank: i64,
    #[serde(rename = "totalPnlUsd")]
    #[serde(default)]
    pub total_pnl_usd: StringEncodedDecimal,
    #[serde(rename = "totalTrades")]
    #[serde(default)]
    pub total_trades: i64,
    #[serde(rename = "totalWagered")]
    #[serde(default)]
    pub total_wagered: StringEncodedDecimal,
    #[serde(default)]
    pub username: String,
    #[serde(rename = "winRate")]
    #[serde(default)]
    pub win_rate: StringEncodedDecimal,
    #[serde(default)]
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
    level: Option<StringEncodedDecimal>,
    losses: Option<i64>,
    most_profitable_list: Option<MostProfitableList>,
    photo_id: Option<String>,
    rank: Option<i64>,
    total_pnl_usd: Option<StringEncodedDecimal>,
    total_trades: Option<i64>,
    total_wagered: Option<StringEncodedDecimal>,
    username: Option<String>,
    win_rate: Option<StringEncodedDecimal>,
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

    pub fn level(mut self, value: StringEncodedDecimal) -> Self {
        self.level = Some(value);
        self
    }

    pub fn losses(mut self, value: i64) -> Self {
        self.losses = Some(value);
        self
    }

    pub fn most_profitable_list(mut self, value: MostProfitableList) -> Self {
        self.most_profitable_list = Some(value);
        self
    }

    pub fn photo_id(mut self, value: impl Into<String>) -> Self {
        self.photo_id = Some(value.into());
        self
    }

    pub fn rank(mut self, value: i64) -> Self {
        self.rank = Some(value);
        self
    }

    pub fn total_pnl_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.total_pnl_usd = Some(value);
        self
    }

    pub fn total_trades(mut self, value: i64) -> Self {
        self.total_trades = Some(value);
        self
    }

    pub fn total_wagered(mut self, value: StringEncodedDecimal) -> Self {
        self.total_wagered = Some(value);
        self
    }

    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    pub fn win_rate(mut self, value: StringEncodedDecimal) -> Self {
        self.win_rate = Some(value);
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
    /// - [`rank`](ProfileResponseBuilder::rank)
    /// - [`total_pnl_usd`](ProfileResponseBuilder::total_pnl_usd)
    /// - [`total_trades`](ProfileResponseBuilder::total_trades)
    /// - [`total_wagered`](ProfileResponseBuilder::total_wagered)
    /// - [`username`](ProfileResponseBuilder::username)
    /// - [`win_rate`](ProfileResponseBuilder::win_rate)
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
            most_profitable_list: self.most_profitable_list,
            photo_id: self.photo_id,
            rank: self.rank.ok_or_else(|| BuildError::missing_field("rank"))?,
            total_pnl_usd: self
                .total_pnl_usd
                .ok_or_else(|| BuildError::missing_field("total_pnl_usd"))?,
            total_trades: self
                .total_trades
                .ok_or_else(|| BuildError::missing_field("total_trades"))?,
            total_wagered: self
                .total_wagered
                .ok_or_else(|| BuildError::missing_field("total_wagered"))?,
            username: self
                .username
                .ok_or_else(|| BuildError::missing_field("username"))?,
            win_rate: self
                .win_rate
                .ok_or_else(|| BuildError::missing_field("win_rate"))?,
            wins: self.wins.ok_or_else(|| BuildError::missing_field("wins"))?,
        })
    }
}
