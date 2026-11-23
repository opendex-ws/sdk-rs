pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WalletWithdrawConfirmRequest {
    #[serde(rename = "fundingOperationId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub funding_operation_id: Option<String>,
    #[serde(rename = "orgSignature")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub org_signature: Option<OrgSignature>,
    /// Owner proof over `ownerProof.message` from the prepare response. Required when `signatureModel=owner_proof`.
    #[serde(rename = "ownerProof")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_proof: Option<WalletWithdrawOwnerProof>,
    /// Auth preview token for this owner approval.
    #[serde(rename = "previewId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_id: Option<String>,
    /// Optional linked-wallet signature over `transactionToSign`. It is required only when the prepare response has `signatureModel=client`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    /// The `transactionToSign` string from the prepare step, sent back unchanged.
    #[serde(rename = "transactionToSign")]
    pub transaction_to_sign: String,
}

impl WalletWithdrawConfirmRequest {
    pub fn builder() -> WalletWithdrawConfirmRequestBuilder {
        <WalletWithdrawConfirmRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletWithdrawConfirmRequestBuilder {
    funding_operation_id: Option<String>,
    org_signature: Option<OrgSignature>,
    owner_proof: Option<WalletWithdrawOwnerProof>,
    preview_id: Option<String>,
    signature: Option<String>,
    transaction_to_sign: Option<String>,
}

impl WalletWithdrawConfirmRequestBuilder {
    pub fn funding_operation_id(mut self, value: impl Into<String>) -> Self {
        self.funding_operation_id = Some(value.into());
        self
    }

    pub fn org_signature(mut self, value: OrgSignature) -> Self {
        self.org_signature = Some(value);
        self
    }

    pub fn owner_proof(mut self, value: WalletWithdrawOwnerProof) -> Self {
        self.owner_proof = Some(value);
        self
    }

    pub fn preview_id(mut self, value: impl Into<String>) -> Self {
        self.preview_id = Some(value.into());
        self
    }

    pub fn signature(mut self, value: impl Into<String>) -> Self {
        self.signature = Some(value.into());
        self
    }

    pub fn transaction_to_sign(mut self, value: impl Into<String>) -> Self {
        self.transaction_to_sign = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WalletWithdrawConfirmRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`transaction_to_sign`](WalletWithdrawConfirmRequestBuilder::transaction_to_sign)
    pub fn build(self) -> Result<WalletWithdrawConfirmRequest, BuildError> {
        Ok(WalletWithdrawConfirmRequest {
            funding_operation_id: self.funding_operation_id,
            org_signature: self.org_signature,
            owner_proof: self.owner_proof,
            preview_id: self.preview_id,
            signature: self.signature,
            transaction_to_sign: self
                .transaction_to_sign
                .ok_or_else(|| BuildError::missing_field("transaction_to_sign"))?,
        })
    }
}
