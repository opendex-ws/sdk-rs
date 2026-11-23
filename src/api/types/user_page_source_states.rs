pub use crate::prelude::*;

/// Source states for the authenticated `page:user` subscription. Each property identifies the active source for one user-page section; an absent or `null` property means that no active descriptor is represented.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserPageSourceStates {
    /// Active descriptor for the authenticated, parent-owned `referral:commissions_summary` topic used by the user-page commissions summary. If absent or `null`, no active descriptor is represented. If source preparation fails, the property is omitted and `sourceFailures.commissionsSummary` reports the reason and retryability.
    #[serde(rename = "commissionsSummary")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commissions_summary: Option<PageSourceDescriptor>,
    /// Active descriptor for the authenticated, parent-owned `user:favourites` window source used by the user-page favourites section. Its `window` identifies the subscribed window. If absent or `null`, no active descriptor is represented; if source preparation fails, the property is omitted and `sourceFailures.favourites` reports the reason and retryability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub favourites: Option<PageSourceDescriptor>,
    /// Active descriptor for the authenticated, parent-owned `user:profile` topic used by the user-page profile section. If absent or `null`, no active descriptor is represented. If source preparation fails, the property is omitted and `sourceFailures.profile` reports the reason and retryability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<PageSourceDescriptor>,
    /// Active descriptor for the authenticated, parent-owned `referral:code` topic used by the user-page referral-code section. If absent or `null`, no active descriptor is represented. If source preparation fails, the property is omitted and `sourceFailures.referralCode` reports the reason and retryability.
    #[serde(rename = "referralCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referral_code: Option<PageSourceDescriptor>,
    /// Active descriptor for the authenticated, parent-owned `user:settings` topic used by the user-page settings section. If absent or `null`, no active descriptor is represented. If source preparation fails, the property is omitted and `sourceFailures.settings` reports the reason and retryability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<PageSourceDescriptor>,
    /// Active descriptor for the authenticated, parent-owned `user:wallets` topic used by the user-page wallets section. If absent or `null`, no active descriptor is represented. If source preparation fails, the property is omitted and `sourceFailures.wallets` reports the reason and retryability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<PageSourceDescriptor>,
}

impl UserPageSourceStates {
    pub fn builder() -> UserPageSourceStatesBuilder {
        <UserPageSourceStatesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserPageSourceStatesBuilder {
    commissions_summary: Option<PageSourceDescriptor>,
    favourites: Option<PageSourceDescriptor>,
    profile: Option<PageSourceDescriptor>,
    referral_code: Option<PageSourceDescriptor>,
    settings: Option<PageSourceDescriptor>,
    wallets: Option<PageSourceDescriptor>,
}

impl UserPageSourceStatesBuilder {
    pub fn commissions_summary(mut self, value: PageSourceDescriptor) -> Self {
        self.commissions_summary = Some(value);
        self
    }

    pub fn favourites(mut self, value: PageSourceDescriptor) -> Self {
        self.favourites = Some(value);
        self
    }

    pub fn profile(mut self, value: PageSourceDescriptor) -> Self {
        self.profile = Some(value);
        self
    }

    pub fn referral_code(mut self, value: PageSourceDescriptor) -> Self {
        self.referral_code = Some(value);
        self
    }

    pub fn settings(mut self, value: PageSourceDescriptor) -> Self {
        self.settings = Some(value);
        self
    }

    pub fn wallets(mut self, value: PageSourceDescriptor) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserPageSourceStates`].
    pub fn build(self) -> Result<UserPageSourceStates, BuildError> {
        Ok(UserPageSourceStates {
            commissions_summary: self.commissions_summary,
            favourites: self.favourites,
            profile: self.profile,
            referral_code: self.referral_code,
            settings: self.settings,
            wallets: self.wallets,
        })
    }
}
