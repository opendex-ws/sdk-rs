pub use crate::prelude::*;

/// Wallet sign-in status, recovery information, and wallets associated with the sign-in.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WaasSigninInfo {
    /// Whether one or more managed WaaS wallets were provisioned during this sign-in. `true` means at least one required wallet was missing; `false` means all required managed wallets already existed. This value is returned only after wallet lookup or provisioning succeeds.
    pub created: bool,
    /// Whether the wallet sign-in information cannot be recovered.
    #[serde(rename = "recoveryUnavailable")]
    pub recovery_unavailable: bool,
    /// Sealed recovery material returned when missing managed wallets are provisioned and the sign-in request includes a 32-byte X25519 public key in `clientEphemeralPubkey`, encoded as standard base64 or `0x`-prefixed hex. It is `null` when recovery is not requested or all managed wallets already exist. If recovery is requested but no recovery material is returned, sign-in fails with a bad-gateway error instead of returning `null`.
    #[serde(rename = "sealedRecovery")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sealed_recovery: Option<String>,
    /// Wallets associated with this sign-in. Each entry identifies a chain and public key.
    pub wallets: Vec<WaasWalletDto>,
}

impl WaasSigninInfo {
    pub fn builder() -> WaasSigninInfoBuilder {
        <WaasSigninInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WaasSigninInfoBuilder {
    created: Option<bool>,
    recovery_unavailable: Option<bool>,
    sealed_recovery: Option<String>,
    wallets: Option<Vec<WaasWalletDto>>,
}

impl WaasSigninInfoBuilder {
    pub fn created(mut self, value: bool) -> Self {
        self.created = Some(value);
        self
    }

    pub fn recovery_unavailable(mut self, value: bool) -> Self {
        self.recovery_unavailable = Some(value);
        self
    }

    pub fn sealed_recovery(mut self, value: impl Into<String>) -> Self {
        self.sealed_recovery = Some(value.into());
        self
    }

    pub fn wallets(mut self, value: Vec<WaasWalletDto>) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WaasSigninInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created`](WaasSigninInfoBuilder::created)
    /// - [`recovery_unavailable`](WaasSigninInfoBuilder::recovery_unavailable)
    /// - [`wallets`](WaasSigninInfoBuilder::wallets)
    pub fn build(self) -> Result<WaasSigninInfo, BuildError> {
        Ok(WaasSigninInfo {
            created: self
                .created
                .ok_or_else(|| BuildError::missing_field("created"))?,
            recovery_unavailable: self
                .recovery_unavailable
                .ok_or_else(|| BuildError::missing_field("recovery_unavailable"))?,
            sealed_recovery: self.sealed_recovery,
            wallets: self
                .wallets
                .ok_or_else(|| BuildError::missing_field("wallets"))?,
        })
    }
}
