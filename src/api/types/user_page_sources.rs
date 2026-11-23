pub use crate::prelude::*;

/// Configuration for the six authenticated `page:user` sources: profile, wallets, favourites, settings, referral code, and commission summary. These sources have no configurable parameters.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UserPageSources {
    /// Configuration for the user's referral commission-summary source. It has no configurable parameters; `null` or omission is equivalent to `{}` and does not disable the source.
    #[serde(rename = "commissionsSummary")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commissions_summary: Option<FixedPageSource>,
    /// Configuration for the user's favourite-tokens source. It has no configurable parameters; `null` or omission is equivalent to `{}` and does not disable the source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub favourites: Option<FixedPageSource>,
    /// Configuration for the user's profile source. It has no configurable parameters; `null` or omission is equivalent to `{}` and does not disable the source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<FixedPageSource>,
    /// Configuration for the user's referral-code source. It has no configurable parameters; `null` or omission is equivalent to `{}` and does not disable the source.
    #[serde(rename = "referralCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referral_code: Option<FixedPageSource>,
    /// Configuration for the user's settings source. It has no configurable parameters; `null` or omission is equivalent to `{}` and does not disable the source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<FixedPageSource>,
    /// Configuration for the user's wallets and balances source. It has no configurable parameters; `null` or omission is equivalent to `{}` and does not disable the source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<FixedPageSource>,
}

impl UserPageSources {
    pub fn builder() -> UserPageSourcesBuilder {
        <UserPageSourcesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserPageSourcesBuilder {
    commissions_summary: Option<FixedPageSource>,
    favourites: Option<FixedPageSource>,
    profile: Option<FixedPageSource>,
    referral_code: Option<FixedPageSource>,
    settings: Option<FixedPageSource>,
    wallets: Option<FixedPageSource>,
}

impl UserPageSourcesBuilder {
    pub fn commissions_summary(mut self, value: FixedPageSource) -> Self {
        self.commissions_summary = Some(value);
        self
    }

    pub fn favourites(mut self, value: FixedPageSource) -> Self {
        self.favourites = Some(value);
        self
    }

    pub fn profile(mut self, value: FixedPageSource) -> Self {
        self.profile = Some(value);
        self
    }

    pub fn referral_code(mut self, value: FixedPageSource) -> Self {
        self.referral_code = Some(value);
        self
    }

    pub fn settings(mut self, value: FixedPageSource) -> Self {
        self.settings = Some(value);
        self
    }

    pub fn wallets(mut self, value: FixedPageSource) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserPageSources`].
    pub fn build(self) -> Result<UserPageSources, BuildError> {
        Ok(UserPageSources {
            commissions_summary: self.commissions_summary,
            favourites: self.favourites,
            profile: self.profile,
            referral_code: self.referral_code,
            settings: self.settings,
            wallets: self.wallets,
        })
    }
}
