pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsReceiverRow {
    pub senders: i64,
    pub transfers: i64,
    pub wallet: String,
}

impl RingsReceiverRow {
    pub fn builder() -> RingsReceiverRowBuilder {
        <RingsReceiverRowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsReceiverRowBuilder {
    senders: Option<i64>,
    transfers: Option<i64>,
    wallet: Option<String>,
}

impl RingsReceiverRowBuilder {
    pub fn senders(mut self, value: i64) -> Self {
        self.senders = Some(value);
        self
    }

    pub fn transfers(mut self, value: i64) -> Self {
        self.transfers = Some(value);
        self
    }

    pub fn wallet(mut self, value: impl Into<String>) -> Self {
        self.wallet = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RingsReceiverRow`].
    /// This method will fail if any of the following fields are not set:
    /// - [`senders`](RingsReceiverRowBuilder::senders)
    /// - [`transfers`](RingsReceiverRowBuilder::transfers)
    /// - [`wallet`](RingsReceiverRowBuilder::wallet)
    pub fn build(self) -> Result<RingsReceiverRow, BuildError> {
        Ok(RingsReceiverRow {
            senders: self
                .senders
                .ok_or_else(|| BuildError::missing_field("senders"))?,
            transfers: self
                .transfers
                .ok_or_else(|| BuildError::missing_field("transfers"))?,
            wallet: self
                .wallet
                .ok_or_else(|| BuildError::missing_field("wallet"))?,
        })
    }
}
