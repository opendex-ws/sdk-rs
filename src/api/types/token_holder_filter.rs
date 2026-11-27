pub use crate::prelude::*;

/// Filters on holder count and the share of supply held by holder categories. Each range takes an inclusive `min`, `max`, or both; count bounds are non-negative integers. Omitted or `null` ranges are unrestricted.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenHolderFilter {
    /// Range for the share of supply held by bundler wallets. Unavailable data counts as below zero, so a `min` rejects the token but a `max` alone does not.
    #[serde(rename = "bundlerPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bundler_pct: Option<TokenHolderFilterBundlerPct>,
    /// Range for the number of bundler wallets holding the token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bundlers: Option<TokenHolderFilterBundlers>,
    /// Range for the share of supply held by developer wallets. Unavailable data counts as below zero, so a `min` rejects the token but a `max` alone does not.
    #[serde(rename = "devPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dev_pct: Option<TokenHolderFilterDevPct>,
    /// Range for the number of wallets holding the token.
    #[serde(rename = "holderCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holder_count: Option<TokenHolderFilterHolderCount>,
    /// Range for the share of supply held by insider wallets. Unavailable data counts as below zero, so a `min` rejects the token but a `max` alone does not.
    #[serde(rename = "insiderPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insider_pct: Option<TokenHolderFilterInsiderPct>,
    /// Range for the number of insider wallets still holding the token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insiders: Option<TokenHolderFilterInsiders>,
    /// Range for the share of supply held by sniper wallets. Unavailable data counts as below zero, so a `min` rejects the token but a `max` alone does not.
    #[serde(rename = "sniperPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sniper_pct: Option<TokenHolderFilterSniperPct>,
    /// Range for the number of sniper wallets still holding the token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snipers: Option<TokenHolderFilterSnipers>,
    /// Range for the share of supply held by the ten largest holders. Unavailable data counts as below zero, so a `min` rejects the token but a `max` alone does not. A token with zero total supply always passes.
    #[serde(rename = "top10Pct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_10_pct: Option<TokenHolderFilterTop10Pct>,
    /// Range for the share of supply held by trader wallets. Unavailable data counts as below zero, so a `min` rejects the token but a `max` alone does not.
    #[serde(rename = "traderPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trader_pct: Option<TokenHolderFilterTraderPct>,
    /// Range for the number of trader wallets holding the token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traders: Option<TokenHolderFilterTraders>,
}

impl TokenHolderFilter {
    pub fn builder() -> TokenHolderFilterBuilder {
        <TokenHolderFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenHolderFilterBuilder {
    bundler_pct: Option<TokenHolderFilterBundlerPct>,
    bundlers: Option<TokenHolderFilterBundlers>,
    dev_pct: Option<TokenHolderFilterDevPct>,
    holder_count: Option<TokenHolderFilterHolderCount>,
    insider_pct: Option<TokenHolderFilterInsiderPct>,
    insiders: Option<TokenHolderFilterInsiders>,
    sniper_pct: Option<TokenHolderFilterSniperPct>,
    snipers: Option<TokenHolderFilterSnipers>,
    top_10_pct: Option<TokenHolderFilterTop10Pct>,
    trader_pct: Option<TokenHolderFilterTraderPct>,
    traders: Option<TokenHolderFilterTraders>,
}

impl TokenHolderFilterBuilder {
    pub fn bundler_pct(mut self, value: TokenHolderFilterBundlerPct) -> Self {
        self.bundler_pct = Some(value);
        self
    }

    pub fn bundlers(mut self, value: TokenHolderFilterBundlers) -> Self {
        self.bundlers = Some(value);
        self
    }

    pub fn dev_pct(mut self, value: TokenHolderFilterDevPct) -> Self {
        self.dev_pct = Some(value);
        self
    }

    pub fn holder_count(mut self, value: TokenHolderFilterHolderCount) -> Self {
        self.holder_count = Some(value);
        self
    }

    pub fn insider_pct(mut self, value: TokenHolderFilterInsiderPct) -> Self {
        self.insider_pct = Some(value);
        self
    }

    pub fn insiders(mut self, value: TokenHolderFilterInsiders) -> Self {
        self.insiders = Some(value);
        self
    }

    pub fn sniper_pct(mut self, value: TokenHolderFilterSniperPct) -> Self {
        self.sniper_pct = Some(value);
        self
    }

    pub fn snipers(mut self, value: TokenHolderFilterSnipers) -> Self {
        self.snipers = Some(value);
        self
    }

    pub fn top_10_pct(mut self, value: TokenHolderFilterTop10Pct) -> Self {
        self.top_10_pct = Some(value);
        self
    }

    pub fn trader_pct(mut self, value: TokenHolderFilterTraderPct) -> Self {
        self.trader_pct = Some(value);
        self
    }

    pub fn traders(mut self, value: TokenHolderFilterTraders) -> Self {
        self.traders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenHolderFilter`].
    pub fn build(self) -> Result<TokenHolderFilter, BuildError> {
        Ok(TokenHolderFilter {
            bundler_pct: self.bundler_pct,
            bundlers: self.bundlers,
            dev_pct: self.dev_pct,
            holder_count: self.holder_count,
            insider_pct: self.insider_pct,
            insiders: self.insiders,
            sniper_pct: self.sniper_pct,
            snipers: self.snipers,
            top_10_pct: self.top_10_pct,
            trader_pct: self.trader_pct,
            traders: self.traders,
        })
    }
}
