pub use crate::prelude::*;

/// Composite token filter. Each non-`null` group independently constrains the token; omitted or `null` groups impose no constraint.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenFilter {
    /// Trading activity criteria, per time window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity: Option<TokenActivityFilter>,
    /// Inclusive range for the request-scoped call count. With source filters, this uses the deduplicated union of calls that match selected built-in and custom integration, caller, and metadata clauses.
    #[serde(rename = "callCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_count: Option<TokenFilterCallCount>,
    /// Holder count and holder-category share criteria.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holders: Option<TokenHolderFilter>,
    /// Market cap, liquidity, and token age criteria.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<TokenMarketFilter>,
    /// Chain, platform, and graduation criteria.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<TokenFilterScope>,
    /// Contract-safety criteria. Each field constrains results in one direction only and the opposite value is ignored, except `honeypot: true` and `proxy: true`, which are rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security: Option<TokenSecurityFilter>,
    /// Social-link criteria. Only `true` constrains results; `false` is ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub socials: Option<TokenSocialFilter>,
    /// Caller, Telegram connection, Telegram sender, and wallet criteria. A token matches when any listed source called it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<TokenSourceFilter>,
    /// Buy, sell, and transfer tax ranges. A token with no tax data never matches a supplied bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax: Option<TokenTaxFilter>,
    /// Theses posted about the token in the last 30 days. See `GET /v2/wallets/thesis`.
    #[serde(rename = "thesisCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thesis_count: Option<TokenFilterThesisCount>,
    /// Tweets that named the token. Counted over the 7 days before the scanner
    /// started plus every one since, so it is not an all-time total.
    #[serde(rename = "tweetCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tweet_count: Option<TokenFilterTweetCount>,
}

impl TokenFilter {
    pub fn builder() -> TokenFilterBuilder {
        <TokenFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenFilterBuilder {
    activity: Option<TokenActivityFilter>,
    call_count: Option<TokenFilterCallCount>,
    holders: Option<TokenHolderFilter>,
    market: Option<TokenMarketFilter>,
    scope: Option<TokenFilterScope>,
    security: Option<TokenSecurityFilter>,
    socials: Option<TokenSocialFilter>,
    sources: Option<TokenSourceFilter>,
    tax: Option<TokenTaxFilter>,
    thesis_count: Option<TokenFilterThesisCount>,
    tweet_count: Option<TokenFilterTweetCount>,
}

impl TokenFilterBuilder {
    pub fn activity(mut self, value: TokenActivityFilter) -> Self {
        self.activity = Some(value);
        self
    }

    pub fn call_count(mut self, value: TokenFilterCallCount) -> Self {
        self.call_count = Some(value);
        self
    }

    pub fn holders(mut self, value: TokenHolderFilter) -> Self {
        self.holders = Some(value);
        self
    }

    pub fn market(mut self, value: TokenMarketFilter) -> Self {
        self.market = Some(value);
        self
    }

    pub fn scope(mut self, value: TokenFilterScope) -> Self {
        self.scope = Some(value);
        self
    }

    pub fn security(mut self, value: TokenSecurityFilter) -> Self {
        self.security = Some(value);
        self
    }

    pub fn socials(mut self, value: TokenSocialFilter) -> Self {
        self.socials = Some(value);
        self
    }

    pub fn sources(mut self, value: TokenSourceFilter) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn tax(mut self, value: TokenTaxFilter) -> Self {
        self.tax = Some(value);
        self
    }

    pub fn thesis_count(mut self, value: TokenFilterThesisCount) -> Self {
        self.thesis_count = Some(value);
        self
    }

    pub fn tweet_count(mut self, value: TokenFilterTweetCount) -> Self {
        self.tweet_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenFilter`].
    pub fn build(self) -> Result<TokenFilter, BuildError> {
        Ok(TokenFilter {
            activity: self.activity,
            call_count: self.call_count,
            holders: self.holders,
            market: self.market,
            scope: self.scope,
            security: self.security,
            socials: self.socials,
            sources: self.sources,
            tax: self.tax,
            thesis_count: self.thesis_count,
            tweet_count: self.tweet_count,
        })
    }
}
