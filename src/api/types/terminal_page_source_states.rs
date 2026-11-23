pub use crate::prelude::*;

/// Source descriptors for each section of a terminal page. Each populated property identifies the section’s resolved topic, source kind, ownership, and optional subscription window; an unavailable descriptor may be omitted or set to `null`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TerminalPageSourceStates {
    /// Resolved source descriptor for the terminal page’s token-call feed, using a cursor-based subscription window. If no descriptor is available, this property may be omitted or set to `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calls: Option<PageSourceDescriptor>,
    /// Resolved source descriptor for the terminal page’s candle data, using a candle subscription window for the token. If no descriptor is available, this property may be omitted or set to `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub candles: Option<PageSourceDescriptor>,
    /// Resolved source descriptor for the terminal page’s developer-token data, using a cursor-based subscription window. If no descriptor is available, this property may be omitted or set to `null`.
    #[serde(rename = "devTokens")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dev_tokens: Option<PageSourceDescriptor>,
    /// Resolved source descriptor for the terminal page’s holder data, using a cursor-based subscription window. If no descriptor is available, this property may be omitted or set to `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holders: Option<PageSourceDescriptor>,
    /// Resolved source descriptor for the terminal page’s token-safety data, using a subscription window. If no descriptor is available, this property may be omitted or set to `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub safety: Option<PageSourceDescriptor>,
    /// Resolved source descriptor for the terminal page’s swap data, using a filtered swap subscription window. If no descriptor is available, this property may be omitted or set to `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swaps: Option<PageSourceDescriptor>,
    /// Resolved source descriptor for the terminal page’s token snapshot and statistics data, using the token-statistics topic. If no descriptor is available, this property may be omitted or set to `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<PageSourceDescriptor>,
    /// Resolved source descriptor for the terminal page’s top-trader data, using a subscription window. If no descriptor is available, this property may be omitted or set to `null`.
    #[serde(rename = "topTraders")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_traders: Option<PageSourceDescriptor>,
}

impl TerminalPageSourceStates {
    pub fn builder() -> TerminalPageSourceStatesBuilder {
        <TerminalPageSourceStatesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TerminalPageSourceStatesBuilder {
    calls: Option<PageSourceDescriptor>,
    candles: Option<PageSourceDescriptor>,
    dev_tokens: Option<PageSourceDescriptor>,
    holders: Option<PageSourceDescriptor>,
    safety: Option<PageSourceDescriptor>,
    swaps: Option<PageSourceDescriptor>,
    token: Option<PageSourceDescriptor>,
    top_traders: Option<PageSourceDescriptor>,
}

impl TerminalPageSourceStatesBuilder {
    pub fn calls(mut self, value: PageSourceDescriptor) -> Self {
        self.calls = Some(value);
        self
    }

    pub fn candles(mut self, value: PageSourceDescriptor) -> Self {
        self.candles = Some(value);
        self
    }

    pub fn dev_tokens(mut self, value: PageSourceDescriptor) -> Self {
        self.dev_tokens = Some(value);
        self
    }

    pub fn holders(mut self, value: PageSourceDescriptor) -> Self {
        self.holders = Some(value);
        self
    }

    pub fn safety(mut self, value: PageSourceDescriptor) -> Self {
        self.safety = Some(value);
        self
    }

    pub fn swaps(mut self, value: PageSourceDescriptor) -> Self {
        self.swaps = Some(value);
        self
    }

    pub fn token(mut self, value: PageSourceDescriptor) -> Self {
        self.token = Some(value);
        self
    }

    pub fn top_traders(mut self, value: PageSourceDescriptor) -> Self {
        self.top_traders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TerminalPageSourceStates`].
    pub fn build(self) -> Result<TerminalPageSourceStates, BuildError> {
        Ok(TerminalPageSourceStates {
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
