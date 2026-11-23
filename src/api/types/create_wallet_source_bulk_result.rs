pub use crate::prelude::*;

/// Outcome for one submitted wallet in a bulk wallet-source request, correlated with the input by `inputIndex`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateWalletSourceBulkResult {
    /// Zero-based index of this wallet in the request.
    #[serde(rename = "inputIndex")]
    pub input_index: i64,
    /// Canonical address used to check for duplicates and existing sources. `null` when validation failed.
    #[serde(rename = "normalizedWalletAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub normalized_wallet_address: Option<String>,
    /// Why the input did not succeed: `INVALID_WALLET_ADDRESS`, `NAME_REQUIRED`, `DUPLICATE_INPUT`, or `CREATE_FAILED`. `null` for `CREATED` and `ALREADY_EXISTS`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Outcome for this input: `CREATED`, `ALREADY_EXISTS` when the user already tracks it, `DUPLICATE_INPUT` for a repeat of an earlier item, `INVALID` for a bad address or blank name, or `FAILED`.
    pub status: CreateWalletSourceBulkResultStatus,
    /// Identity of the created or already tracked source. `null` for every other status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet: Option<WalletSourceIdentity>,
    /// Wallet address exactly as submitted.
    #[serde(rename = "walletAddress")]
    pub wallet_address: String,
}

impl CreateWalletSourceBulkResult {
    pub fn builder() -> CreateWalletSourceBulkResultBuilder {
        <CreateWalletSourceBulkResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateWalletSourceBulkResultBuilder {
    input_index: Option<i64>,
    normalized_wallet_address: Option<String>,
    reason: Option<String>,
    status: Option<CreateWalletSourceBulkResultStatus>,
    wallet: Option<WalletSourceIdentity>,
    wallet_address: Option<String>,
}

impl CreateWalletSourceBulkResultBuilder {
    pub fn input_index(mut self, value: i64) -> Self {
        self.input_index = Some(value);
        self
    }

    pub fn normalized_wallet_address(mut self, value: impl Into<String>) -> Self {
        self.normalized_wallet_address = Some(value.into());
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    pub fn status(mut self, value: CreateWalletSourceBulkResultStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn wallet(mut self, value: WalletSourceIdentity) -> Self {
        self.wallet = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: impl Into<String>) -> Self {
        self.wallet_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateWalletSourceBulkResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`input_index`](CreateWalletSourceBulkResultBuilder::input_index)
    /// - [`status`](CreateWalletSourceBulkResultBuilder::status)
    /// - [`wallet_address`](CreateWalletSourceBulkResultBuilder::wallet_address)
    pub fn build(self) -> Result<CreateWalletSourceBulkResult, BuildError> {
        Ok(CreateWalletSourceBulkResult {
            input_index: self
                .input_index
                .ok_or_else(|| BuildError::missing_field("input_index"))?,
            normalized_wallet_address: self.normalized_wallet_address,
            reason: self.reason,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            wallet: self.wallet,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
