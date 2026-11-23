pub use crate::prelude::*;

/// Result of POST /v2/referral/withdrawals or GET by idempotency key.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AffiliateWithdrawalResponse {
    #[serde(rename = "availableLamports")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_lamports: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<AffiliateClaimChain>,
    #[serde(rename = "estimatedGasCost")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_gas_cost: Option<EstimatedGasCost>,
    /// One claim leg per token on an EVM chain.
    #[serde(rename = "evmLegs")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evm_legs: Option<Vec<AffiliateEvmClaimLeg>>,
    #[serde(rename = "explorerUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explorer_url: Option<String>,
    #[serde(rename = "failureCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure_code: Option<String>,
    #[serde(rename = "failureMessage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure_message: Option<String>,
    #[serde(rename = "gasMode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_mode: Option<AffiliateGasMode>,
    #[serde(rename = "idempotencyKey")]
    pub idempotency_key: String,
    pub recipient: String,
    #[serde(rename = "requiredLamports")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required_lamports: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sol: Option<AffiliateWithdrawalLeg>,
    /// Request-level status. Not success merely because Engine accepted the RPC.
    pub status: String,
    #[serde(rename = "transactionSignature")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_signature: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usdc: Option<AffiliateWithdrawalLeg>,
}

impl AffiliateWithdrawalResponse {
    pub fn builder() -> AffiliateWithdrawalResponseBuilder {
        <AffiliateWithdrawalResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AffiliateWithdrawalResponseBuilder {
    available_lamports: Option<i64>,
    chain: Option<AffiliateClaimChain>,
    estimated_gas_cost: Option<EstimatedGasCost>,
    evm_legs: Option<Vec<AffiliateEvmClaimLeg>>,
    explorer_url: Option<String>,
    failure_code: Option<String>,
    failure_message: Option<String>,
    gas_mode: Option<AffiliateGasMode>,
    idempotency_key: Option<String>,
    recipient: Option<String>,
    required_lamports: Option<i64>,
    sol: Option<AffiliateWithdrawalLeg>,
    status: Option<String>,
    transaction_signature: Option<String>,
    usdc: Option<AffiliateWithdrawalLeg>,
}

impl AffiliateWithdrawalResponseBuilder {
    pub fn available_lamports(mut self, value: i64) -> Self {
        self.available_lamports = Some(value);
        self
    }

    pub fn chain(mut self, value: AffiliateClaimChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn estimated_gas_cost(mut self, value: EstimatedGasCost) -> Self {
        self.estimated_gas_cost = Some(value);
        self
    }

    pub fn evm_legs(mut self, value: Vec<AffiliateEvmClaimLeg>) -> Self {
        self.evm_legs = Some(value);
        self
    }

    pub fn explorer_url(mut self, value: impl Into<String>) -> Self {
        self.explorer_url = Some(value.into());
        self
    }

    pub fn failure_code(mut self, value: impl Into<String>) -> Self {
        self.failure_code = Some(value.into());
        self
    }

    pub fn failure_message(mut self, value: impl Into<String>) -> Self {
        self.failure_message = Some(value.into());
        self
    }

    pub fn gas_mode(mut self, value: AffiliateGasMode) -> Self {
        self.gas_mode = Some(value);
        self
    }

    pub fn idempotency_key(mut self, value: impl Into<String>) -> Self {
        self.idempotency_key = Some(value.into());
        self
    }

    pub fn recipient(mut self, value: impl Into<String>) -> Self {
        self.recipient = Some(value.into());
        self
    }

    pub fn required_lamports(mut self, value: i64) -> Self {
        self.required_lamports = Some(value);
        self
    }

    pub fn sol(mut self, value: AffiliateWithdrawalLeg) -> Self {
        self.sol = Some(value);
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn transaction_signature(mut self, value: impl Into<String>) -> Self {
        self.transaction_signature = Some(value.into());
        self
    }

    pub fn usdc(mut self, value: AffiliateWithdrawalLeg) -> Self {
        self.usdc = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AffiliateWithdrawalResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`idempotency_key`](AffiliateWithdrawalResponseBuilder::idempotency_key)
    /// - [`recipient`](AffiliateWithdrawalResponseBuilder::recipient)
    /// - [`status`](AffiliateWithdrawalResponseBuilder::status)
    pub fn build(self) -> Result<AffiliateWithdrawalResponse, BuildError> {
        Ok(AffiliateWithdrawalResponse {
            available_lamports: self.available_lamports,
            chain: self.chain,
            estimated_gas_cost: self.estimated_gas_cost,
            evm_legs: self.evm_legs,
            explorer_url: self.explorer_url,
            failure_code: self.failure_code,
            failure_message: self.failure_message,
            gas_mode: self.gas_mode,
            idempotency_key: self
                .idempotency_key
                .ok_or_else(|| BuildError::missing_field("idempotency_key"))?,
            recipient: self
                .recipient
                .ok_or_else(|| BuildError::missing_field("recipient"))?,
            required_lamports: self.required_lamports,
            sol: self.sol,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            transaction_signature: self.transaction_signature,
            usdc: self.usdc,
        })
    }
}
