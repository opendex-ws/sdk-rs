pub use crate::prelude::*;

/// Parameters for a `scanner:trenches` subscription. Set `phase` to select the token lifecycle phase and its ordering; provide token filters as top-level fields. A supplied filter value overrides the corresponding phase preset, while an unset filter allows that preset to apply. `rankBy`, `orderBy`, and `timeFrame` are not accepted.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScannerTrenchesSubscriptionParams {
    /// Trading activity criteria, per time window. `graduating` adds one-hour minimums for the criteria you leave unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity: Option<TokenActivityFilter>,
    /// Inclusive range for the request-scoped call count. With source filters, this uses the deduplicated union of calls that match selected built-in and custom integration, caller, and metadata clauses.
    #[serde(rename = "callCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_count: Option<ScannerTrenchesSubscriptionParamsCallCount>,
    /// Last page of the window. Omit it for a live window on page 1; sending it alone gives a live window through that page.
    #[serde(rename = "endCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
    /// Holder count and holder-category share criteria.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holders: Option<TokenHolderFilter>,
    /// Market cap, liquidity, and token age criteria. `graduating` and `graduated` cap age at 24 hours when you supply no age range at all.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<TokenMarketFilter>,
    /// Bonding-curve phase to list. The phase fixes the ordering and supplies filter defaults, which your own filter values replace.
    pub phase: TrenchesPhase,
    /// Chain and platform criteria; `phase` owns the graduation state. Platforms fall back to the launchpad set when you supply none.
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
    /// First page of a fixed window. Omit it to start at page 1. It requires `endCursor` and may span at most 25 pages.
    #[serde(rename = "startCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_cursor: Option<String>,
    /// Buy, sell, and transfer tax ranges. A token with no tax data never matches a supplied bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax: Option<TokenTaxFilter>,
    /// Theses posted about the token in the last 30 days. See `GET /v2/wallets/thesis`.
    #[serde(rename = "thesisCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thesis_count: Option<ScannerTrenchesSubscriptionParamsThesisCount>,
    /// Tweets that named the token. Counted over the 7 days before the scanner
    /// started plus every one since, so it is not an all-time total.
    #[serde(rename = "tweetCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tweet_count: Option<ScannerTrenchesSubscriptionParamsTweetCount>,
}

impl ScannerTrenchesSubscriptionParams {
    pub fn builder() -> ScannerTrenchesSubscriptionParamsBuilder {
        <ScannerTrenchesSubscriptionParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerTrenchesSubscriptionParamsBuilder {
    activity: Option<TokenActivityFilter>,
    call_count: Option<ScannerTrenchesSubscriptionParamsCallCount>,
    end_cursor: Option<String>,
    holders: Option<TokenHolderFilter>,
    market: Option<TokenMarketFilter>,
    phase: Option<TrenchesPhase>,
    scope: Option<TokenFilterScope>,
    security: Option<TokenSecurityFilter>,
    socials: Option<TokenSocialFilter>,
    sources: Option<TokenSourceFilter>,
    start_cursor: Option<String>,
    tax: Option<TokenTaxFilter>,
    thesis_count: Option<ScannerTrenchesSubscriptionParamsThesisCount>,
    tweet_count: Option<ScannerTrenchesSubscriptionParamsTweetCount>,
}

impl ScannerTrenchesSubscriptionParamsBuilder {
    pub fn activity(mut self, value: TokenActivityFilter) -> Self {
        self.activity = Some(value);
        self
    }

    pub fn call_count(mut self, value: ScannerTrenchesSubscriptionParamsCallCount) -> Self {
        self.call_count = Some(value);
        self
    }

    pub fn end_cursor(mut self, value: impl Into<String>) -> Self {
        self.end_cursor = Some(value.into());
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

    pub fn phase(mut self, value: TrenchesPhase) -> Self {
        self.phase = Some(value);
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

    pub fn start_cursor(mut self, value: impl Into<String>) -> Self {
        self.start_cursor = Some(value.into());
        self
    }

    pub fn tax(mut self, value: TokenTaxFilter) -> Self {
        self.tax = Some(value);
        self
    }

    pub fn thesis_count(mut self, value: ScannerTrenchesSubscriptionParamsThesisCount) -> Self {
        self.thesis_count = Some(value);
        self
    }

    pub fn tweet_count(mut self, value: ScannerTrenchesSubscriptionParamsTweetCount) -> Self {
        self.tweet_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerTrenchesSubscriptionParams`].
    /// This method will fail if any of the following fields are not set:
    /// - [`phase`](ScannerTrenchesSubscriptionParamsBuilder::phase)
    pub fn build(self) -> Result<ScannerTrenchesSubscriptionParams, BuildError> {
        Ok(ScannerTrenchesSubscriptionParams {
            activity: self.activity,
            call_count: self.call_count,
            end_cursor: self.end_cursor,
            holders: self.holders,
            market: self.market,
            phase: self
                .phase
                .ok_or_else(|| BuildError::missing_field("phase"))?,
            scope: self.scope,
            security: self.security,
            socials: self.socials,
            sources: self.sources,
            start_cursor: self.start_cursor,
            tax: self.tax,
            thesis_count: self.thesis_count,
            tweet_count: self.tweet_count,
        })
    }
}
