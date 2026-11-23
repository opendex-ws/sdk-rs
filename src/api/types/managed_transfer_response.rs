pub use crate::prelude::*;

/// Result of `POST /v2/user/wallets/managed-transfer`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ManagedTransferResponse {
    #[serde(rename = "createsDestinationAccount")]
    pub creates_destination_account: bool,
    #[serde(rename = "dryRun")]
    pub dry_run: bool,
    #[serde(rename = "feePayer")]
    pub fee_payer: String,
    #[serde(rename = "fundingMode")]
    pub funding_mode: String,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    #[serde(rename = "sourceAddress")]
    pub source_address: String,
    #[serde(rename = "sponsorFeeAtomic")]
    pub sponsor_fee_atomic: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<WalletWithdrawConfirmStatus>,
}

impl ManagedTransferResponse {
    pub fn builder() -> ManagedTransferResponseBuilder {
        <ManagedTransferResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ManagedTransferResponseBuilder {
    creates_destination_account: Option<bool>,
    dry_run: Option<bool>,
    fee_payer: Option<String>,
    funding_mode: Option<String>,
    id: Option<String>,
    signature: Option<String>,
    source_address: Option<String>,
    sponsor_fee_atomic: Option<String>,
    status: Option<WalletWithdrawConfirmStatus>,
}

impl ManagedTransferResponseBuilder {
    pub fn creates_destination_account(mut self, value: bool) -> Self {
        self.creates_destination_account = Some(value);
        self
    }

    pub fn dry_run(mut self, value: bool) -> Self {
        self.dry_run = Some(value);
        self
    }

    pub fn fee_payer(mut self, value: impl Into<String>) -> Self {
        self.fee_payer = Some(value.into());
        self
    }

    pub fn funding_mode(mut self, value: impl Into<String>) -> Self {
        self.funding_mode = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn signature(mut self, value: impl Into<String>) -> Self {
        self.signature = Some(value.into());
        self
    }

    pub fn source_address(mut self, value: impl Into<String>) -> Self {
        self.source_address = Some(value.into());
        self
    }

    pub fn sponsor_fee_atomic(mut self, value: impl Into<String>) -> Self {
        self.sponsor_fee_atomic = Some(value.into());
        self
    }

    pub fn status(mut self, value: WalletWithdrawConfirmStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ManagedTransferResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`creates_destination_account`](ManagedTransferResponseBuilder::creates_destination_account)
    /// - [`dry_run`](ManagedTransferResponseBuilder::dry_run)
    /// - [`fee_payer`](ManagedTransferResponseBuilder::fee_payer)
    /// - [`funding_mode`](ManagedTransferResponseBuilder::funding_mode)
    /// - [`id`](ManagedTransferResponseBuilder::id)
    /// - [`source_address`](ManagedTransferResponseBuilder::source_address)
    /// - [`sponsor_fee_atomic`](ManagedTransferResponseBuilder::sponsor_fee_atomic)
    pub fn build(self) -> Result<ManagedTransferResponse, BuildError> {
        Ok(ManagedTransferResponse {
            creates_destination_account: self
                .creates_destination_account
                .ok_or_else(|| BuildError::missing_field("creates_destination_account"))?,
            dry_run: self
                .dry_run
                .ok_or_else(|| BuildError::missing_field("dry_run"))?,
            fee_payer: self
                .fee_payer
                .ok_or_else(|| BuildError::missing_field("fee_payer"))?,
            funding_mode: self
                .funding_mode
                .ok_or_else(|| BuildError::missing_field("funding_mode"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            signature: self.signature,
            source_address: self
                .source_address
                .ok_or_else(|| BuildError::missing_field("source_address"))?,
            sponsor_fee_atomic: self
                .sponsor_fee_atomic
                .ok_or_else(|| BuildError::missing_field("sponsor_fee_atomic"))?,
            status: self.status,
        })
    }
}
