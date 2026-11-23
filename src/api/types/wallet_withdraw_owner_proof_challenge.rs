pub use crate::prelude::*;

/// The readable text the owner signs. `ts` and `validUntil` are unix seconds.
/// `ref` is the first 8 hex chars of the action digest. `previewId` is the auth-backend
/// token that the Google owner-proof start needs; it is passed through unchanged.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WalletWithdrawOwnerProofChallenge {
    /// Proof type the owner must give, `wallet` or `google`.
    pub kind: WalletWithdrawOwnerProofKind,
    /// Readable text of the withdrawal. The owner signs these exact bytes (wallet) or binds them in the Google token nonce.
    pub message: String,
    /// Token for the Google owner-proof start. Pass it unchanged.
    #[serde(rename = "previewId")]
    pub preview_id: String,
    /// Short reference of the withdrawal, the first 8 hex characters of its digest.
    pub r#ref: String,
    /// Challenge time as Unix seconds. Send it back unchanged in `ownerProof.ts`.
    pub ts: i64,
    /// Challenge expiry as Unix seconds. Confirming after it returns HTTP 409 with `PROOF_EXPIRED`.
    #[serde(rename = "validUntil")]
    pub valid_until: i64,
}

impl WalletWithdrawOwnerProofChallenge {
    pub fn builder() -> WalletWithdrawOwnerProofChallengeBuilder {
        <WalletWithdrawOwnerProofChallengeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletWithdrawOwnerProofChallengeBuilder {
    kind: Option<WalletWithdrawOwnerProofKind>,
    message: Option<String>,
    preview_id: Option<String>,
    r#ref: Option<String>,
    ts: Option<i64>,
    valid_until: Option<i64>,
}

impl WalletWithdrawOwnerProofChallengeBuilder {
    pub fn kind(mut self, value: WalletWithdrawOwnerProofKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn preview_id(mut self, value: impl Into<String>) -> Self {
        self.preview_id = Some(value.into());
        self
    }

    pub fn r#ref(mut self, value: impl Into<String>) -> Self {
        self.r#ref = Some(value.into());
        self
    }

    pub fn ts(mut self, value: i64) -> Self {
        self.ts = Some(value);
        self
    }

    pub fn valid_until(mut self, value: i64) -> Self {
        self.valid_until = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletWithdrawOwnerProofChallenge`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](WalletWithdrawOwnerProofChallengeBuilder::kind)
    /// - [`message`](WalletWithdrawOwnerProofChallengeBuilder::message)
    /// - [`preview_id`](WalletWithdrawOwnerProofChallengeBuilder::preview_id)
    /// - [`r#ref`](WalletWithdrawOwnerProofChallengeBuilder::r#ref)
    /// - [`ts`](WalletWithdrawOwnerProofChallengeBuilder::ts)
    /// - [`valid_until`](WalletWithdrawOwnerProofChallengeBuilder::valid_until)
    pub fn build(self) -> Result<WalletWithdrawOwnerProofChallenge, BuildError> {
        Ok(WalletWithdrawOwnerProofChallenge {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
            preview_id: self
                .preview_id
                .ok_or_else(|| BuildError::missing_field("preview_id"))?,
            r#ref: self
                .r#ref
                .ok_or_else(|| BuildError::missing_field("r#ref"))?,
            ts: self.ts.ok_or_else(|| BuildError::missing_field("ts"))?,
            valid_until: self
                .valid_until
                .ok_or_else(|| BuildError::missing_field("valid_until"))?,
        })
    }
}
