pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsSummaryResponse {
    #[serde(rename = "activeWallets")]
    pub active_wallets: i64,
    #[serde(rename = "botWallets")]
    pub bot_wallets: Vec<String>,
    pub funded: i64,
    pub pairs: i64,
    pub registered: i64,
    #[serde(rename = "sentPrivately")]
    pub sent_privately: i64,
    #[serde(rename = "solInPool")]
    pub sol_in_pool: String,
    pub transactions: i64,
    #[serde(rename = "usdcInPool")]
    pub usdc_in_pool: String,
}

impl RingsSummaryResponse {
    pub fn builder() -> RingsSummaryResponseBuilder {
        <RingsSummaryResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsSummaryResponseBuilder {
    active_wallets: Option<i64>,
    bot_wallets: Option<Vec<String>>,
    funded: Option<i64>,
    pairs: Option<i64>,
    registered: Option<i64>,
    sent_privately: Option<i64>,
    sol_in_pool: Option<String>,
    transactions: Option<i64>,
    usdc_in_pool: Option<String>,
}

impl RingsSummaryResponseBuilder {
    pub fn active_wallets(mut self, value: i64) -> Self {
        self.active_wallets = Some(value);
        self
    }

    pub fn bot_wallets(mut self, value: Vec<String>) -> Self {
        self.bot_wallets = Some(value);
        self
    }

    pub fn funded(mut self, value: i64) -> Self {
        self.funded = Some(value);
        self
    }

    pub fn pairs(mut self, value: i64) -> Self {
        self.pairs = Some(value);
        self
    }

    pub fn registered(mut self, value: i64) -> Self {
        self.registered = Some(value);
        self
    }

    pub fn sent_privately(mut self, value: i64) -> Self {
        self.sent_privately = Some(value);
        self
    }

    pub fn sol_in_pool(mut self, value: impl Into<String>) -> Self {
        self.sol_in_pool = Some(value.into());
        self
    }

    pub fn transactions(mut self, value: i64) -> Self {
        self.transactions = Some(value);
        self
    }

    pub fn usdc_in_pool(mut self, value: impl Into<String>) -> Self {
        self.usdc_in_pool = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RingsSummaryResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`active_wallets`](RingsSummaryResponseBuilder::active_wallets)
    /// - [`bot_wallets`](RingsSummaryResponseBuilder::bot_wallets)
    /// - [`funded`](RingsSummaryResponseBuilder::funded)
    /// - [`pairs`](RingsSummaryResponseBuilder::pairs)
    /// - [`registered`](RingsSummaryResponseBuilder::registered)
    /// - [`sent_privately`](RingsSummaryResponseBuilder::sent_privately)
    /// - [`sol_in_pool`](RingsSummaryResponseBuilder::sol_in_pool)
    /// - [`transactions`](RingsSummaryResponseBuilder::transactions)
    /// - [`usdc_in_pool`](RingsSummaryResponseBuilder::usdc_in_pool)
    pub fn build(self) -> Result<RingsSummaryResponse, BuildError> {
        Ok(RingsSummaryResponse {
            active_wallets: self
                .active_wallets
                .ok_or_else(|| BuildError::missing_field("active_wallets"))?,
            bot_wallets: self
                .bot_wallets
                .ok_or_else(|| BuildError::missing_field("bot_wallets"))?,
            funded: self
                .funded
                .ok_or_else(|| BuildError::missing_field("funded"))?,
            pairs: self
                .pairs
                .ok_or_else(|| BuildError::missing_field("pairs"))?,
            registered: self
                .registered
                .ok_or_else(|| BuildError::missing_field("registered"))?,
            sent_privately: self
                .sent_privately
                .ok_or_else(|| BuildError::missing_field("sent_privately"))?,
            sol_in_pool: self
                .sol_in_pool
                .ok_or_else(|| BuildError::missing_field("sol_in_pool"))?,
            transactions: self
                .transactions
                .ok_or_else(|| BuildError::missing_field("transactions"))?,
            usdc_in_pool: self
                .usdc_in_pool
                .ok_or_else(|| BuildError::missing_field("usdc_in_pool"))?,
        })
    }
}
