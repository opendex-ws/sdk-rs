pub use crate::prelude::*;

/// Per-section query parameters for terminal-page data. Omit an entry or set it to `null` to use that section’s default query; providing an entry does not disable the section.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TerminalPageSources {
    /// Query parameters for the terminal calls section, or `null` or omitted to use the default first-page query. The query supports an optional cursor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calls: Option<TokenCallsQuery>,
    /// Candle window. Omit it for the last 300 one-second price candles. `timeframe` is required, and `count` cannot join `from` with `to`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub candles: Option<TokenCandlesQuery>,
    /// Cursor for the developer-tokens section. The section still loads when you omit it.
    #[serde(rename = "devTokens")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dev_tokens: Option<TokenDevTokensQuery>,
    /// Query parameters for the terminal holders section, or `null` or omitted to use the default first-page query. The query supports an optional cursor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holders: Option<TokenHoldersQuery>,
    /// Empty marker. The safety section loads whether or not you send it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub safety: Option<FixedPageSource>,
    /// Filters for the swaps section. Omit it for the newest 50 swaps, outliers excluded. `limit` is rejected here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swaps: Option<TokenSwapsQuery>,
    /// Empty marker. The token section loads whether or not you send it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<FixedPageSource>,
    /// Empty marker. The top-traders section loads whether or not you send it.
    #[serde(rename = "topTraders")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_traders: Option<TokenTopTradersQuery>,
}

impl TerminalPageSources {
    pub fn builder() -> TerminalPageSourcesBuilder {
        <TerminalPageSourcesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TerminalPageSourcesBuilder {
    calls: Option<TokenCallsQuery>,
    candles: Option<TokenCandlesQuery>,
    dev_tokens: Option<TokenDevTokensQuery>,
    holders: Option<TokenHoldersQuery>,
    safety: Option<FixedPageSource>,
    swaps: Option<TokenSwapsQuery>,
    token: Option<FixedPageSource>,
    top_traders: Option<TokenTopTradersQuery>,
}

impl TerminalPageSourcesBuilder {
    pub fn calls(mut self, value: TokenCallsQuery) -> Self {
        self.calls = Some(value);
        self
    }

    pub fn candles(mut self, value: TokenCandlesQuery) -> Self {
        self.candles = Some(value);
        self
    }

    pub fn dev_tokens(mut self, value: TokenDevTokensQuery) -> Self {
        self.dev_tokens = Some(value);
        self
    }

    pub fn holders(mut self, value: TokenHoldersQuery) -> Self {
        self.holders = Some(value);
        self
    }

    pub fn safety(mut self, value: FixedPageSource) -> Self {
        self.safety = Some(value);
        self
    }

    pub fn swaps(mut self, value: TokenSwapsQuery) -> Self {
        self.swaps = Some(value);
        self
    }

    pub fn token(mut self, value: FixedPageSource) -> Self {
        self.token = Some(value);
        self
    }

    pub fn top_traders(mut self, value: TokenTopTradersQuery) -> Self {
        self.top_traders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TerminalPageSources`].
    pub fn build(self) -> Result<TerminalPageSources, BuildError> {
        Ok(TerminalPageSources {
            calls: self.calls,
            candles: self.candles,
            dev_tokens: self.dev_tokens,
            holders: self.holders,
            safety: self.safety,
            swaps: self.swaps,
            token: self.token,
            top_traders: self.top_traders,
        })
    }
}
