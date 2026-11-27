pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsRelayerRow {
    #[serde(rename = "lastTime")]
    pub last_time: i64,
    pub txs: i64,
    pub wallet: String,
    /// Distinct owner wallets whose transactions this wallet paid for.
    pub wallets: i64,
}

impl RingsRelayerRow {
    pub fn builder() -> RingsRelayerRowBuilder {
        <RingsRelayerRowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsRelayerRowBuilder {
    last_time: Option<i64>,
    txs: Option<i64>,
    wallet: Option<String>,
    wallets: Option<i64>,
}

impl RingsRelayerRowBuilder {
    pub fn last_time(mut self, value: i64) -> Self {
        self.last_time = Some(value);
        self
    }

    pub fn txs(mut self, value: i64) -> Self {
        self.txs = Some(value);
        self
    }

    pub fn wallet(mut self, value: impl Into<String>) -> Self {
        self.wallet = Some(value.into());
        self
    }

    pub fn wallets(mut self, value: i64) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsRelayerRow`].
    /// This method will fail if any of the following fields are not set:
    /// - [`last_time`](RingsRelayerRowBuilder::last_time)
    /// - [`txs`](RingsRelayerRowBuilder::txs)
    /// - [`wallet`](RingsRelayerRowBuilder::wallet)
    /// - [`wallets`](RingsRelayerRowBuilder::wallets)
    pub fn build(self) -> Result<RingsRelayerRow, BuildError> {
        Ok(RingsRelayerRow {
            last_time: self.last_time.ok_or_else(|| BuildError::missing_field("last_time"))?,
            txs: self.txs.ok_or_else(|| BuildError::missing_field("txs"))?,
            wallet: self.wallet.ok_or_else(|| BuildError::missing_field("wallet"))?,
            wallets: self.wallets.ok_or_else(|| BuildError::missing_field("wallets"))?,
        })
    }
}
