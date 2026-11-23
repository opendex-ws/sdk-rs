pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsWalletPaidByRow {
    pub transfers: i64,
    pub wallet: String,
}

impl RingsWalletPaidByRow {
    pub fn builder() -> RingsWalletPaidByRowBuilder {
        <RingsWalletPaidByRowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsWalletPaidByRowBuilder {
    transfers: Option<i64>,
    wallet: Option<String>,
}

impl RingsWalletPaidByRowBuilder {
    pub fn transfers(mut self, value: i64) -> Self {
        self.transfers = Some(value);
        self
    }

    pub fn wallet(mut self, value: impl Into<String>) -> Self {
        self.wallet = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RingsWalletPaidByRow`].
    /// This method will fail if any of the following fields are not set:
    /// - [`transfers`](RingsWalletPaidByRowBuilder::transfers)
    /// - [`wallet`](RingsWalletPaidByRowBuilder::wallet)
    pub fn build(self) -> Result<RingsWalletPaidByRow, BuildError> {
        Ok(RingsWalletPaidByRow {
            transfers: self
                .transfers
                .ok_or_else(|| BuildError::missing_field("transfers"))?,
            wallet: self
                .wallet
                .ok_or_else(|| BuildError::missing_field("wallet"))?,
        })
    }
}
