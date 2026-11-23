pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RingsWalletPaidRow {
    pub receiver: RingReceiver,
    pub transfers: i64,
}

impl RingsWalletPaidRow {
    pub fn builder() -> RingsWalletPaidRowBuilder {
        <RingsWalletPaidRowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsWalletPaidRowBuilder {
    receiver: Option<RingReceiver>,
    transfers: Option<i64>,
}

impl RingsWalletPaidRowBuilder {
    pub fn receiver(mut self, value: RingReceiver) -> Self {
        self.receiver = Some(value);
        self
    }

    pub fn transfers(mut self, value: i64) -> Self {
        self.transfers = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsWalletPaidRow`].
    /// This method will fail if any of the following fields are not set:
    /// - [`receiver`](RingsWalletPaidRowBuilder::receiver)
    /// - [`transfers`](RingsWalletPaidRowBuilder::transfers)
    pub fn build(self) -> Result<RingsWalletPaidRow, BuildError> {
        Ok(RingsWalletPaidRow {
            receiver: self
                .receiver
                .ok_or_else(|| BuildError::missing_field("receiver"))?,
            transfers: self
                .transfers
                .ok_or_else(|| BuildError::missing_field("transfers"))?,
        })
    }
}
