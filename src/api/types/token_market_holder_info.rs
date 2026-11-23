pub use crate::prelude::*;

/// Current token holder-distribution summary, including the number of wallets holding the token, counts of wallets in service-defined classifications, and each group’s share of the total token supply. Percentage fields use percent units, so 0.25 means 0.25%.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenMarketHolderInfo {
    /// Number of bundler wallets holding the token.
    pub bundlers: i64,
    /// Share of supply held by bundler wallets. Unavailable data reports 0.
    #[serde(rename = "bundlersPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub bundlers_pct: f64,
    /// Share of supply held by the developer. Unavailable data reports 0.
    #[serde(rename = "devPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub dev_pct: f64,
    /// Number of wallets holding the token.
    #[serde(rename = "holderCount")]
    pub holder_count: i64,
    /// Number of insider wallets holding the token. Insiders are the wallets classified as snipers or bundlers.
    pub insiders: i64,
    /// Share of supply held by insider wallets. Unavailable data reports 0.
    #[serde(rename = "insidersPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub insiders_pct: f64,
    /// Number of sniper wallets holding the token.
    pub snipers: i64,
    /// Share of supply held by sniper wallets.
    #[serde(rename = "snipersPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub snipers_pct: f64,
    /// Share of supply held by the ten largest wallets. Unavailable data reports 0.
    #[serde(rename = "top10Pct")]
    #[serde(with = "crate::core::number_serializers")]
    pub top10pct: f64,
    /// Number of trader wallets, meaning bots, holding the token.
    pub traders: i64,
    /// Share of supply held by trader wallets. Unavailable data reports 0.
    #[serde(rename = "tradersPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub traders_pct: f64,
}

impl TokenMarketHolderInfo {
    pub fn builder() -> TokenMarketHolderInfoBuilder {
        <TokenMarketHolderInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketHolderInfoBuilder {
    bundlers: Option<i64>,
    bundlers_pct: Option<f64>,
    dev_pct: Option<f64>,
    holder_count: Option<i64>,
    insiders: Option<i64>,
    insiders_pct: Option<f64>,
    snipers: Option<i64>,
    snipers_pct: Option<f64>,
    top10pct: Option<f64>,
    traders: Option<i64>,
    traders_pct: Option<f64>,
}

impl TokenMarketHolderInfoBuilder {
    pub fn bundlers(mut self, value: i64) -> Self {
        self.bundlers = Some(value);
        self
    }

    pub fn bundlers_pct(mut self, value: f64) -> Self {
        self.bundlers_pct = Some(value);
        self
    }

    pub fn dev_pct(mut self, value: f64) -> Self {
        self.dev_pct = Some(value);
        self
    }

    pub fn holder_count(mut self, value: i64) -> Self {
        self.holder_count = Some(value);
        self
    }

    pub fn insiders(mut self, value: i64) -> Self {
        self.insiders = Some(value);
        self
    }

    pub fn insiders_pct(mut self, value: f64) -> Self {
        self.insiders_pct = Some(value);
        self
    }

    pub fn snipers(mut self, value: i64) -> Self {
        self.snipers = Some(value);
        self
    }

    pub fn snipers_pct(mut self, value: f64) -> Self {
        self.snipers_pct = Some(value);
        self
    }

    pub fn top10pct(mut self, value: f64) -> Self {
        self.top10pct = Some(value);
        self
    }

    pub fn traders(mut self, value: i64) -> Self {
        self.traders = Some(value);
        self
    }

    pub fn traders_pct(mut self, value: f64) -> Self {
        self.traders_pct = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketHolderInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bundlers`](TokenMarketHolderInfoBuilder::bundlers)
    /// - [`bundlers_pct`](TokenMarketHolderInfoBuilder::bundlers_pct)
    /// - [`dev_pct`](TokenMarketHolderInfoBuilder::dev_pct)
    /// - [`holder_count`](TokenMarketHolderInfoBuilder::holder_count)
    /// - [`insiders`](TokenMarketHolderInfoBuilder::insiders)
    /// - [`insiders_pct`](TokenMarketHolderInfoBuilder::insiders_pct)
    /// - [`snipers`](TokenMarketHolderInfoBuilder::snipers)
    /// - [`snipers_pct`](TokenMarketHolderInfoBuilder::snipers_pct)
    /// - [`top10pct`](TokenMarketHolderInfoBuilder::top10pct)
    /// - [`traders`](TokenMarketHolderInfoBuilder::traders)
    /// - [`traders_pct`](TokenMarketHolderInfoBuilder::traders_pct)
    pub fn build(self) -> Result<TokenMarketHolderInfo, BuildError> {
        Ok(TokenMarketHolderInfo {
            bundlers: self
                .bundlers
                .ok_or_else(|| BuildError::missing_field("bundlers"))?,
            bundlers_pct: self
                .bundlers_pct
                .ok_or_else(|| BuildError::missing_field("bundlers_pct"))?,
            dev_pct: self
                .dev_pct
                .ok_or_else(|| BuildError::missing_field("dev_pct"))?,
            holder_count: self
                .holder_count
                .ok_or_else(|| BuildError::missing_field("holder_count"))?,
            insiders: self
                .insiders
                .ok_or_else(|| BuildError::missing_field("insiders"))?,
            insiders_pct: self
                .insiders_pct
                .ok_or_else(|| BuildError::missing_field("insiders_pct"))?,
            snipers: self
                .snipers
                .ok_or_else(|| BuildError::missing_field("snipers"))?,
            snipers_pct: self
                .snipers_pct
                .ok_or_else(|| BuildError::missing_field("snipers_pct"))?,
            top10pct: self
                .top10pct
                .ok_or_else(|| BuildError::missing_field("top10pct"))?,
            traders: self
                .traders
                .ok_or_else(|| BuildError::missing_field("traders"))?,
            traders_pct: self
                .traders_pct
                .ok_or_else(|| BuildError::missing_field("traders_pct"))?,
        })
    }
}
