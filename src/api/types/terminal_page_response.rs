pub use crate::prelude::*;

/// Full token terminal page payload.
///
/// Aggregates token info, live stats, recent trades, top traders, holder distribution,
/// 1-second candles, developer tokens, safety analysis, and caller signals. Each field
/// is independently fetched — a failure in one (e.g. holders DB timeout) returns `null`
/// for that field while the rest of the page data is still returned.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TerminalPageResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calls: Option<TokenCallsResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub candles: Option<CandlesResponse>,
    #[serde(rename = "devTokens")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dev_tokens: Option<DevTokensResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holders: Option<HoldersResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub safety: Option<SafetyResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stats: Option<StandaloneStatsResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<TokenInfoResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traders: Option<TradersResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trades: Option<TradesResponse>,
}

impl TerminalPageResponse {
    pub fn builder() -> TerminalPageResponseBuilder {
        <TerminalPageResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TerminalPageResponseBuilder {
    calls: Option<TokenCallsResponse>,
    candles: Option<CandlesResponse>,
    dev_tokens: Option<DevTokensResponse>,
    holders: Option<HoldersResponse>,
    safety: Option<SafetyResponse>,
    stats: Option<StandaloneStatsResponse>,
    token: Option<TokenInfoResponse>,
    traders: Option<TradersResponse>,
    trades: Option<TradesResponse>,
}

impl TerminalPageResponseBuilder {
    pub fn calls(mut self, value: TokenCallsResponse) -> Self {
        self.calls = Some(value);
        self
    }

    pub fn candles(mut self, value: CandlesResponse) -> Self {
        self.candles = Some(value);
        self
    }

    pub fn dev_tokens(mut self, value: DevTokensResponse) -> Self {
        self.dev_tokens = Some(value);
        self
    }

    pub fn holders(mut self, value: HoldersResponse) -> Self {
        self.holders = Some(value);
        self
    }

    pub fn safety(mut self, value: SafetyResponse) -> Self {
        self.safety = Some(value);
        self
    }

    pub fn stats(mut self, value: StandaloneStatsResponse) -> Self {
        self.stats = Some(value);
        self
    }

    pub fn token(mut self, value: TokenInfoResponse) -> Self {
        self.token = Some(value);
        self
    }

    pub fn traders(mut self, value: TradersResponse) -> Self {
        self.traders = Some(value);
        self
    }

    pub fn trades(mut self, value: TradesResponse) -> Self {
        self.trades = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TerminalPageResponse`].
    pub fn build(self) -> Result<TerminalPageResponse, BuildError> {
        Ok(TerminalPageResponse {
            calls: self.calls,
            candles: self.candles,
            dev_tokens: self.dev_tokens,
            holders: self.holders,
            safety: self.safety,
            stats: self.stats,
            token: self.token,
            traders: self.traders,
            trades: self.trades,
        })
    }
}
