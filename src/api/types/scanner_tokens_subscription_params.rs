pub use crate::prelude::*;

/// Parameters for selecting, filtering, sorting, and paginating a scanner token subscription.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ScannerTokensSubscriptionParams {
    /// Trading activity criteria, per time window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity: Option<TokenActivityFilter>,
    /// Inclusive range for the request-scoped call count. With source filters, this uses the deduplicated union of calls that match selected built-in and custom integration, caller, and metadata clauses.
    #[serde(rename = "callCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_count: Option<ScannerTokensSubscriptionParamsCallCount>,
    /// Last page of the window. Omit it for a live window on page 1; sending it alone gives a live window through that page.
    #[serde(rename = "endCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
    /// Holder count and holder-category share criteria.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holders: Option<TokenHolderFilter>,
    /// Market cap, liquidity, and token age criteria.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<TokenMarketFilter>,
    /// Sort direction. Defaults to the view's direction, which is `desc` for every current view.
    #[serde(rename = "orderBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<OrderBy>,
    /// Metric to rank results by. Defaults to the view's ranking, or `trending` without a view.
    #[serde(rename = "rankBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank_by: Option<RankBy>,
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
    pub thesis_count: Option<ScannerTokensSubscriptionParamsThesisCount>,
    /// Window the time-dependent metrics and ranking cover. Defaults to the view's window, or `24H`.
    #[serde(rename = "timeFrame")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_frame: Option<TimeFrame>,
    /// Tweets that named the token. Counted over the 7 days before the scanner
    /// started plus every one since, so it is not an all-time total.
    #[serde(rename = "tweetCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tweet_count: Option<ScannerTokensSubscriptionParamsTweetCount>,
    /// Ranking preset for the subscription. Defaults to `trending`. Set `rankBy`, `orderBy`, or `timeFrame` to override part of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<ScannerView>,
}

impl ScannerTokensSubscriptionParams {
    pub fn builder() -> ScannerTokensSubscriptionParamsBuilder {
        <ScannerTokensSubscriptionParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerTokensSubscriptionParamsBuilder {
    activity: Option<TokenActivityFilter>,
    call_count: Option<ScannerTokensSubscriptionParamsCallCount>,
    end_cursor: Option<String>,
    holders: Option<TokenHolderFilter>,
    market: Option<TokenMarketFilter>,
    order_by: Option<OrderBy>,
    rank_by: Option<RankBy>,
    scope: Option<TokenFilterScope>,
    security: Option<TokenSecurityFilter>,
    socials: Option<TokenSocialFilter>,
    sources: Option<TokenSourceFilter>,
    start_cursor: Option<String>,
    tax: Option<TokenTaxFilter>,
    thesis_count: Option<ScannerTokensSubscriptionParamsThesisCount>,
    time_frame: Option<TimeFrame>,
    tweet_count: Option<ScannerTokensSubscriptionParamsTweetCount>,
    view: Option<ScannerView>,
}

impl ScannerTokensSubscriptionParamsBuilder {
    pub fn activity(mut self, value: TokenActivityFilter) -> Self {
        self.activity = Some(value);
        self
    }

    pub fn call_count(mut self, value: ScannerTokensSubscriptionParamsCallCount) -> Self {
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

    pub fn order_by(mut self, value: OrderBy) -> Self {
        self.order_by = Some(value);
        self
    }

    pub fn rank_by(mut self, value: RankBy) -> Self {
        self.rank_by = Some(value);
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

    pub fn thesis_count(mut self, value: ScannerTokensSubscriptionParamsThesisCount) -> Self {
        self.thesis_count = Some(value);
        self
    }

    pub fn time_frame(mut self, value: TimeFrame) -> Self {
        self.time_frame = Some(value);
        self
    }

    pub fn tweet_count(mut self, value: ScannerTokensSubscriptionParamsTweetCount) -> Self {
        self.tweet_count = Some(value);
        self
    }

    pub fn view(mut self, value: ScannerView) -> Self {
        self.view = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerTokensSubscriptionParams`].
    pub fn build(self) -> Result<ScannerTokensSubscriptionParams, BuildError> {
        Ok(ScannerTokensSubscriptionParams {
            activity: self.activity,
            call_count: self.call_count,
            end_cursor: self.end_cursor,
            holders: self.holders,
            market: self.market,
            order_by: self.order_by,
            rank_by: self.rank_by,
            scope: self.scope,
            security: self.security,
            socials: self.socials,
            sources: self.sources,
            start_cursor: self.start_cursor,
            tax: self.tax,
            thesis_count: self.thesis_count,
            time_frame: self.time_frame,
            tweet_count: self.tweet_count,
            view: self.view,
        })
    }
}
