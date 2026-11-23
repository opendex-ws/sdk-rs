pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct FlowRow {
    #[serde(rename = "buysUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub buys_usd: f64,
    pub chain: String,
    #[serde(rename = "netUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub net_usd: f64,
    /// Solana wallets in the row with a positive published 30-day score.
    /// Robinhood wallets are counted in `wallets` and never in this number.
    pub profitable: i64,
    /// Solana wallets in the row whose 30-day score we have looked up.
    pub scored: i64,
    #[serde(rename = "sellsUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub sells_usd: f64,
    pub token: String,
    pub wallets: i64,
}

impl FlowRow {
    pub fn builder() -> FlowRowBuilder {
        <FlowRowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FlowRowBuilder {
    buys_usd: Option<f64>,
    chain: Option<String>,
    net_usd: Option<f64>,
    profitable: Option<i64>,
    scored: Option<i64>,
    sells_usd: Option<f64>,
    token: Option<String>,
    wallets: Option<i64>,
}

impl FlowRowBuilder {
    pub fn buys_usd(mut self, value: f64) -> Self {
        self.buys_usd = Some(value);
        self
    }

    pub fn chain(mut self, value: impl Into<String>) -> Self {
        self.chain = Some(value.into());
        self
    }

    pub fn net_usd(mut self, value: f64) -> Self {
        self.net_usd = Some(value);
        self
    }

    pub fn profitable(mut self, value: i64) -> Self {
        self.profitable = Some(value);
        self
    }

    pub fn scored(mut self, value: i64) -> Self {
        self.scored = Some(value);
        self
    }

    pub fn sells_usd(mut self, value: f64) -> Self {
        self.sells_usd = Some(value);
        self
    }

    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    pub fn wallets(mut self, value: i64) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FlowRow`].
    /// This method will fail if any of the following fields are not set:
    /// - [`buys_usd`](FlowRowBuilder::buys_usd)
    /// - [`chain`](FlowRowBuilder::chain)
    /// - [`net_usd`](FlowRowBuilder::net_usd)
    /// - [`profitable`](FlowRowBuilder::profitable)
    /// - [`scored`](FlowRowBuilder::scored)
    /// - [`sells_usd`](FlowRowBuilder::sells_usd)
    /// - [`token`](FlowRowBuilder::token)
    /// - [`wallets`](FlowRowBuilder::wallets)
    pub fn build(self) -> Result<FlowRow, BuildError> {
        Ok(FlowRow {
            buys_usd: self
                .buys_usd
                .ok_or_else(|| BuildError::missing_field("buys_usd"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            net_usd: self
                .net_usd
                .ok_or_else(|| BuildError::missing_field("net_usd"))?,
            profitable: self
                .profitable
                .ok_or_else(|| BuildError::missing_field("profitable"))?,
            scored: self
                .scored
                .ok_or_else(|| BuildError::missing_field("scored"))?,
            sells_usd: self
                .sells_usd
                .ok_or_else(|| BuildError::missing_field("sells_usd"))?,
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
            wallets: self
                .wallets
                .ok_or_else(|| BuildError::missing_field("wallets"))?,
        })
    }
}
