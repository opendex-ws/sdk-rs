pub use crate::prelude::*;

/// Composite response for a terminal token page. Each data section contains a different kind of token information and may be `null`; meta is always present and reports recoverable source failures.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TerminalPageResponse {
    /// Cursor-paginated call history for the token, or `null` when the source fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calls: Option<TokenCallsResponse>,
    /// OHLCV candles for the requested window, or `null` when the source fails. A successful read with no data returns `candles: []`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub candles: Option<CandlesResponse>,
    /// Other tokens by the same developer, with statistics. `null` when the source fails or no developer data exists.
    #[serde(rename = "devTokens")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dev_tokens: Option<DevTokensResponse>,
    /// Cursor-paginated holder list, or `null` when the source fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holders: Option<TokenHoldersResponse>,
    /// Sections that failed to load, and whether retrying may help. Empty when everything loaded.
    pub meta: PageMeta,
    /// Audit and holder-safety data for the token, or `null` when the source fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub safety: Option<TokenSafetyResponse>,
    /// Cursor-paginated swap history, or `null` when the source fails. Defaults to the newest 50 swaps with outliers excluded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swaps: Option<TokenSwapsResponse>,
    /// Token market snapshot with metadata and the suggested auto-slippage, or `null` when the source fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<TokenSnapshot>,
    /// Top traders for the token, or `null` when the source fails.
    #[serde(rename = "topTraders")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_traders: Option<TokenTopTradersResponse>,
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
    holders: Option<TokenHoldersResponse>,
    meta: Option<PageMeta>,
    safety: Option<TokenSafetyResponse>,
    swaps: Option<TokenSwapsResponse>,
    token: Option<TokenSnapshot>,
    top_traders: Option<TokenTopTradersResponse>,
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

    pub fn holders(mut self, value: TokenHoldersResponse) -> Self {
        self.holders = Some(value);
        self
    }

    pub fn meta(mut self, value: PageMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn safety(mut self, value: TokenSafetyResponse) -> Self {
        self.safety = Some(value);
        self
    }

    pub fn swaps(mut self, value: TokenSwapsResponse) -> Self {
        self.swaps = Some(value);
        self
    }

    pub fn token(mut self, value: TokenSnapshot) -> Self {
        self.token = Some(value);
        self
    }

    pub fn top_traders(mut self, value: TokenTopTradersResponse) -> Self {
        self.top_traders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TerminalPageResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`meta`](TerminalPageResponseBuilder::meta)
    pub fn build(self) -> Result<TerminalPageResponse, BuildError> {
        Ok(TerminalPageResponse {
            calls: self.calls,
            candles: self.candles,
            dev_tokens: self.dev_tokens,
            holders: self.holders,
            meta: self.meta.ok_or_else(|| BuildError::missing_field("meta"))?,
            safety: self.safety,
            swaps: self.swaps,
            token: self.token,
            top_traders: self.top_traders,
        })
    }
}
