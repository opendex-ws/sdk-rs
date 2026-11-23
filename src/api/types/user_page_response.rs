pub use crate::prelude::*;

/// Aggregated page data for the authenticated user. Each section is loaded independently and may be `null` if its source fails; use meta.sourceFailures to identify unavailable sections.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UserPageResponse {
    /// Referral commission totals per chain and overall, or `null` when the source fails. Chains with nothing earned report zero.
    #[serde(rename = "commissionsSummary")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commissions_summary: Option<CommissionSummaryResponse>,
    /// The user's first page of favourite tokens, or `null` when the source fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub favourites: Option<UserFavouritesResponse>,
    /// Metadata for the page response, including failures reported separately for individual data sources.
    pub meta: PageMeta,
    /// The user's profile, or `null` when the source fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<ProfileResponse>,
    /// The user's referral code, which is their username when they have one. `null` when the source fails.
    #[serde(rename = "referralCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referral_code: Option<ReferralCodeResponse>,
    /// The user's settings, or `null` when the source fails. Users with nothing saved get the defaults.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<SettingsResponse>,
    /// The user's wallets and their assets, or `null` when the source fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<UserWalletsResponse>,
}

impl UserPageResponse {
    pub fn builder() -> UserPageResponseBuilder {
        <UserPageResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserPageResponseBuilder {
    commissions_summary: Option<CommissionSummaryResponse>,
    favourites: Option<UserFavouritesResponse>,
    meta: Option<PageMeta>,
    profile: Option<ProfileResponse>,
    referral_code: Option<ReferralCodeResponse>,
    settings: Option<SettingsResponse>,
    wallets: Option<UserWalletsResponse>,
}

impl UserPageResponseBuilder {
    pub fn commissions_summary(mut self, value: CommissionSummaryResponse) -> Self {
        self.commissions_summary = Some(value);
        self
    }

    pub fn favourites(mut self, value: UserFavouritesResponse) -> Self {
        self.favourites = Some(value);
        self
    }

    pub fn meta(mut self, value: PageMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn profile(mut self, value: ProfileResponse) -> Self {
        self.profile = Some(value);
        self
    }

    pub fn referral_code(mut self, value: ReferralCodeResponse) -> Self {
        self.referral_code = Some(value);
        self
    }

    pub fn settings(mut self, value: SettingsResponse) -> Self {
        self.settings = Some(value);
        self
    }

    pub fn wallets(mut self, value: UserWalletsResponse) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserPageResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`meta`](UserPageResponseBuilder::meta)
    pub fn build(self) -> Result<UserPageResponse, BuildError> {
        Ok(UserPageResponse {
            commissions_summary: self.commissions_summary,
            favourites: self.favourites,
            meta: self.meta.ok_or_else(|| BuildError::missing_field("meta"))?,
            profile: self.profile,
            referral_code: self.referral_code,
            settings: self.settings,
            wallets: self.wallets,
        })
    }
}
