pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsSenderRow {
    pub receivers: i64,
    pub transfers: i64,
    pub wallet: String,
}

impl RingsSenderRow {
    pub fn builder() -> RingsSenderRowBuilder {
        <RingsSenderRowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsSenderRowBuilder {
    receivers: Option<i64>,
    transfers: Option<i64>,
    wallet: Option<String>,
}

impl RingsSenderRowBuilder {
    pub fn receivers(mut self, value: i64) -> Self {
        self.receivers = Some(value);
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

    /// Consumes the builder and constructs a [`RingsSenderRow`].
    /// This method will fail if any of the following fields are not set:
    /// - [`receivers`](RingsSenderRowBuilder::receivers)
    /// - [`transfers`](RingsSenderRowBuilder::transfers)
    /// - [`wallet`](RingsSenderRowBuilder::wallet)
    pub fn build(self) -> Result<RingsSenderRow, BuildError> {
        Ok(RingsSenderRow {
            receivers: self
                .receivers
                .ok_or_else(|| BuildError::missing_field("receivers"))?,
            transfers: self
                .transfers
                .ok_or_else(|| BuildError::missing_field("transfers"))?,
            wallet: self
                .wallet
                .ok_or_else(|| BuildError::missing_field("wallet"))?,
        })
    }
}
