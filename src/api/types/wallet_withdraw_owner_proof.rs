pub use crate::prelude::*;

/// Owner proof over the challenge message. A wallet proof has `signature`; a Google proof has `idToken`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WalletWithdrawOwnerProof {
    /// Google ID token with the challenge nonce. Required for `google`, not allowed for `wallet`.
    #[serde(rename = "idToken")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_token: Option<String>,
    /// Proof type, `wallet` or `google`. It must match the challenge `kind`.
    pub kind: WalletWithdrawOwnerProofKind,
    /// Wallet signature over the `ownerProof.message` bytes. Required for `wallet`, not allowed for `google`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    /// The challenge `ts`, as Unix seconds.
    pub ts: i64,
}

impl WalletWithdrawOwnerProof {
    pub fn builder() -> WalletWithdrawOwnerProofBuilder {
        <WalletWithdrawOwnerProofBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletWithdrawOwnerProofBuilder {
    id_token: Option<String>,
    kind: Option<WalletWithdrawOwnerProofKind>,
    signature: Option<String>,
    ts: Option<i64>,
}

impl WalletWithdrawOwnerProofBuilder {
    pub fn id_token(mut self, value: impl Into<String>) -> Self {
        self.id_token = Some(value.into());
        self
    }

    pub fn kind(mut self, value: WalletWithdrawOwnerProofKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn signature(mut self, value: impl Into<String>) -> Self {
        self.signature = Some(value.into());
        self
    }

    pub fn ts(mut self, value: i64) -> Self {
        self.ts = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletWithdrawOwnerProof`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](WalletWithdrawOwnerProofBuilder::kind)
    /// - [`ts`](WalletWithdrawOwnerProofBuilder::ts)
    pub fn build(self) -> Result<WalletWithdrawOwnerProof, BuildError> {
        Ok(WalletWithdrawOwnerProof {
            id_token: self.id_token,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            signature: self.signature,
            ts: self.ts.ok_or_else(|| BuildError::missing_field("ts"))?,
        })
    }
}
