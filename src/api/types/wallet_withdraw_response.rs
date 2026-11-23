pub use crate::prelude::*;

/// Prepared withdrawal for SOL or RH. It includes the exact transaction payload, the managed source wallet, and the required signature model. The withdrawal is not broadcast during this step.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WalletWithdrawResponse {
    #[serde(rename = "destinationAmountAtomic")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination_amount_atomic: Option<String>,
    /// Venue credit from the final quote for the exact prepared net transfer.
    #[serde(rename = "expectedCreditAtomic")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_credit_atomic: Option<String>,
    /// Final Relay deposit owner after the prepared net-amount quote.
    #[serde(rename = "finalDestinationAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub final_destination_address: Option<String>,
    /// Funding quote for an EVM withdrawal. Absent for Solana.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub funding: Option<WalletWithdrawFunding>,
    #[serde(rename = "fundingOperationId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub funding_operation_id: Option<String>,
    /// Last Solana block height at which `transactionToSign` is still valid. Confirming after it returns HTTP 409.
    #[serde(rename = "lastValidBlockHeight")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_valid_block_height: Option<i64>,
    #[serde(rename = "minimumCreditAtomic")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_credit_atomic: Option<String>,
    #[serde(rename = "networkFeeAsset")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_fee_asset: Option<String>,
    #[serde(rename = "networkFeeAtomic")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_fee_atomic: Option<String>,
    /// SOL rent for a destination USDC account, separate from the network fee.
    #[serde(rename = "networkRentAtomic")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_rent_atomic: Option<String>,
    #[serde(rename = "orgSignatureMessage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub org_signature_message: Option<String>,
    /// Readable owner-proof challenge. Present when `signatureModel` is `owner_proof`.
    #[serde(rename = "ownerProof")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_proof: Option<WalletWithdrawOwnerProofChallenge>,
    /// Selects who must sign `transactionToSign` before confirmation.
    #[serde(rename = "signatureModel")]
    pub signature_model: WalletWithdrawSignatureModel,
    /// Address of the managed wallet that supplies the withdrawal amount.
    #[serde(rename = "sourceAddress")]
    pub source_address: String,
    /// Sponsor charge in Solana USDC atomic units, separate for SOL funding.
    #[serde(rename = "sponsorFeeAtomic")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sponsor_fee_atomic: Option<String>,
    /// Debit in the selected source asset. Fees in another asset are separate.
    #[serde(rename = "totalDebitAtomic")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_debit_atomic: Option<String>,
    /// Exact payload for the prepared withdrawal. Send it back unchanged. Sign it first only when `signatureModel` is `client`.
    #[serde(rename = "transactionToSign")]
    pub transaction_to_sign: String,
}

impl WalletWithdrawResponse {
    pub fn builder() -> WalletWithdrawResponseBuilder {
        <WalletWithdrawResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletWithdrawResponseBuilder {
    destination_amount_atomic: Option<String>,
    expected_credit_atomic: Option<String>,
    final_destination_address: Option<String>,
    funding: Option<WalletWithdrawFunding>,
    funding_operation_id: Option<String>,
    last_valid_block_height: Option<i64>,
    minimum_credit_atomic: Option<String>,
    network_fee_asset: Option<String>,
    network_fee_atomic: Option<String>,
    network_rent_atomic: Option<String>,
    org_signature_message: Option<String>,
    owner_proof: Option<WalletWithdrawOwnerProofChallenge>,
    signature_model: Option<WalletWithdrawSignatureModel>,
    source_address: Option<String>,
    sponsor_fee_atomic: Option<String>,
    total_debit_atomic: Option<String>,
    transaction_to_sign: Option<String>,
}

impl WalletWithdrawResponseBuilder {
    pub fn destination_amount_atomic(mut self, value: impl Into<String>) -> Self {
        self.destination_amount_atomic = Some(value.into());
        self
    }

    pub fn expected_credit_atomic(mut self, value: impl Into<String>) -> Self {
        self.expected_credit_atomic = Some(value.into());
        self
    }

    pub fn final_destination_address(mut self, value: impl Into<String>) -> Self {
        self.final_destination_address = Some(value.into());
        self
    }

    pub fn funding(mut self, value: WalletWithdrawFunding) -> Self {
        self.funding = Some(value);
        self
    }

    pub fn funding_operation_id(mut self, value: impl Into<String>) -> Self {
        self.funding_operation_id = Some(value.into());
        self
    }

    pub fn last_valid_block_height(mut self, value: i64) -> Self {
        self.last_valid_block_height = Some(value);
        self
    }

    pub fn minimum_credit_atomic(mut self, value: impl Into<String>) -> Self {
        self.minimum_credit_atomic = Some(value.into());
        self
    }

    pub fn network_fee_asset(mut self, value: impl Into<String>) -> Self {
        self.network_fee_asset = Some(value.into());
        self
    }

    pub fn network_fee_atomic(mut self, value: impl Into<String>) -> Self {
        self.network_fee_atomic = Some(value.into());
        self
    }

    pub fn network_rent_atomic(mut self, value: impl Into<String>) -> Self {
        self.network_rent_atomic = Some(value.into());
        self
    }

    pub fn org_signature_message(mut self, value: impl Into<String>) -> Self {
        self.org_signature_message = Some(value.into());
        self
    }

    pub fn owner_proof(mut self, value: WalletWithdrawOwnerProofChallenge) -> Self {
        self.owner_proof = Some(value);
        self
    }

    pub fn signature_model(mut self, value: WalletWithdrawSignatureModel) -> Self {
        self.signature_model = Some(value);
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

    pub fn total_debit_atomic(mut self, value: impl Into<String>) -> Self {
        self.total_debit_atomic = Some(value.into());
        self
    }

    pub fn transaction_to_sign(mut self, value: impl Into<String>) -> Self {
        self.transaction_to_sign = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WalletWithdrawResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`signature_model`](WalletWithdrawResponseBuilder::signature_model)
    /// - [`source_address`](WalletWithdrawResponseBuilder::source_address)
    /// - [`transaction_to_sign`](WalletWithdrawResponseBuilder::transaction_to_sign)
    pub fn build(self) -> Result<WalletWithdrawResponse, BuildError> {
        Ok(WalletWithdrawResponse {
            destination_amount_atomic: self.destination_amount_atomic,
            expected_credit_atomic: self.expected_credit_atomic,
            final_destination_address: self.final_destination_address,
            funding: self.funding,
            funding_operation_id: self.funding_operation_id,
            last_valid_block_height: self.last_valid_block_height,
            minimum_credit_atomic: self.minimum_credit_atomic,
            network_fee_asset: self.network_fee_asset,
            network_fee_atomic: self.network_fee_atomic,
            network_rent_atomic: self.network_rent_atomic,
            org_signature_message: self.org_signature_message,
            owner_proof: self.owner_proof,
            signature_model: self
                .signature_model
                .ok_or_else(|| BuildError::missing_field("signature_model"))?,
            source_address: self
                .source_address
                .ok_or_else(|| BuildError::missing_field("source_address"))?,
            sponsor_fee_atomic: self.sponsor_fee_atomic,
            total_debit_atomic: self.total_debit_atomic,
            transaction_to_sign: self
                .transaction_to_sign
                .ok_or_else(|| BuildError::missing_field("transaction_to_sign"))?,
        })
    }
}
