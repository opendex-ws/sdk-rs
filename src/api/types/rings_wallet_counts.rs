pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsWalletCounts {
    pub deposits: i64,
    #[serde(rename = "transfersReceived")]
    pub transfers_received: i64,
    #[serde(rename = "transfersSent")]
    pub transfers_sent: i64,
    #[serde(rename = "walletsPaid")]
    pub wallets_paid: i64,
    pub withdrawals: i64,
}

impl RingsWalletCounts {
    pub fn builder() -> RingsWalletCountsBuilder {
        <RingsWalletCountsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsWalletCountsBuilder {
    deposits: Option<i64>,
    transfers_received: Option<i64>,
    transfers_sent: Option<i64>,
    wallets_paid: Option<i64>,
    withdrawals: Option<i64>,
}

impl RingsWalletCountsBuilder {
    pub fn deposits(mut self, value: i64) -> Self {
        self.deposits = Some(value);
        self
    }

    pub fn transfers_received(mut self, value: i64) -> Self {
        self.transfers_received = Some(value);
        self
    }

    pub fn transfers_sent(mut self, value: i64) -> Self {
        self.transfers_sent = Some(value);
        self
    }

    pub fn wallets_paid(mut self, value: i64) -> Self {
        self.wallets_paid = Some(value);
        self
    }

    pub fn withdrawals(mut self, value: i64) -> Self {
        self.withdrawals = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsWalletCounts`].
    /// This method will fail if any of the following fields are not set:
    /// - [`deposits`](RingsWalletCountsBuilder::deposits)
    /// - [`transfers_received`](RingsWalletCountsBuilder::transfers_received)
    /// - [`transfers_sent`](RingsWalletCountsBuilder::transfers_sent)
    /// - [`wallets_paid`](RingsWalletCountsBuilder::wallets_paid)
    /// - [`withdrawals`](RingsWalletCountsBuilder::withdrawals)
    pub fn build(self) -> Result<RingsWalletCounts, BuildError> {
        Ok(RingsWalletCounts {
            deposits: self.deposits.ok_or_else(|| BuildError::missing_field("deposits"))?,
            transfers_received: self.transfers_received.ok_or_else(|| BuildError::missing_field("transfers_received"))?,
            transfers_sent: self.transfers_sent.ok_or_else(|| BuildError::missing_field("transfers_sent"))?,
            wallets_paid: self.wallets_paid.ok_or_else(|| BuildError::missing_field("wallets_paid"))?,
            withdrawals: self.withdrawals.ok_or_else(|| BuildError::missing_field("withdrawals"))?,
        })
    }
}
