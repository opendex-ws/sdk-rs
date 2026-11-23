pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ManagedTransferRequest {
    /// Atomic units (lamports or token base units), decimal string.
    pub amount: String,
    /// Build and price the transfer only.
    #[serde(rename = "dryRun")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
    /// Request id of the organization: 1 to 64 chars of `A-Z a-z 0-9 _ -`. Single use per organization.
    pub id: String,
    /// Signing key id of the organization. Required unless `dryRun`.
    #[serde(rename = "keyId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_id: Option<String>,
    /// Maximum gas fee in atomic USDC units, decimal string. Signed when present.
    #[serde(rename = "maxFeeUsdc")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_fee_usdc: Option<String>,
    /// `SOL`, or the base58 token mint.
    pub mint: String,
    /// 128 lowercase hex chars. Required unless `dryRun`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sig: Option<String>,
    /// Destination wallet, base58.
    pub to: String,
    /// Unix seconds of the org signature. Required unless `dryRun`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ts: Option<i64>,
}

impl ManagedTransferRequest {
    pub fn builder() -> ManagedTransferRequestBuilder {
        <ManagedTransferRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ManagedTransferRequestBuilder {
    amount: Option<String>,
    dry_run: Option<bool>,
    id: Option<String>,
    key_id: Option<String>,
    max_fee_usdc: Option<String>,
    mint: Option<String>,
    sig: Option<String>,
    to: Option<String>,
    ts: Option<i64>,
}

impl ManagedTransferRequestBuilder {
    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn dry_run(mut self, value: bool) -> Self {
        self.dry_run = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn key_id(mut self, value: impl Into<String>) -> Self {
        self.key_id = Some(value.into());
        self
    }

    pub fn max_fee_usdc(mut self, value: impl Into<String>) -> Self {
        self.max_fee_usdc = Some(value.into());
        self
    }

    pub fn mint(mut self, value: impl Into<String>) -> Self {
        self.mint = Some(value.into());
        self
    }

    pub fn sig(mut self, value: impl Into<String>) -> Self {
        self.sig = Some(value.into());
        self
    }

    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    pub fn ts(mut self, value: i64) -> Self {
        self.ts = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ManagedTransferRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](ManagedTransferRequestBuilder::amount)
    /// - [`id`](ManagedTransferRequestBuilder::id)
    /// - [`mint`](ManagedTransferRequestBuilder::mint)
    /// - [`to`](ManagedTransferRequestBuilder::to)
    pub fn build(self) -> Result<ManagedTransferRequest, BuildError> {
        Ok(ManagedTransferRequest {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            dry_run: self.dry_run,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            key_id: self.key_id,
            max_fee_usdc: self.max_fee_usdc,
            mint: self.mint.ok_or_else(|| BuildError::missing_field("mint"))?,
            sig: self.sig,
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
            ts: self.ts,
        })
    }
}
