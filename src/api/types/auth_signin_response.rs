pub use crate::prelude::*;

/// Successful sign-in response containing the JWT for authenticated requests and wallet information associated with the sign-in method.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AuthSigninResponse {
    /// Wallet addresses associated with the verified identity. The list may be empty, including for legacy partner-JWT sign-ins.
    #[serde(rename = "authedWallets")]
    pub authed_wallets: Vec<String>,
    /// Wallet address and chain ID used for Web3 or WaaS sign-in. This field is `null` when the sign-in method does not provide a sign-in wallet, such as legacy partner-JWT sign-in.
    #[serde(rename = "signinWallet")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signin_wallet: Option<SigninWalletResponse>,
    /// JWT authentication token. Store it and send it as `Authorization: Bearer <token>` when calling authenticated endpoints.
    pub token: String,
    /// WaaS sign-in information, including whether managed wallets were created, recovery material availability, and the resulting managed wallets. This field is omitted for legacy sign-ins.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waas: Option<WaasSigninInfo>,
}

impl AuthSigninResponse {
    pub fn builder() -> AuthSigninResponseBuilder {
        <AuthSigninResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuthSigninResponseBuilder {
    authed_wallets: Option<Vec<String>>,
    signin_wallet: Option<SigninWalletResponse>,
    token: Option<String>,
    waas: Option<WaasSigninInfo>,
}

impl AuthSigninResponseBuilder {
    pub fn authed_wallets(mut self, value: Vec<String>) -> Self {
        self.authed_wallets = Some(value);
        self
    }

    pub fn signin_wallet(mut self, value: SigninWalletResponse) -> Self {
        self.signin_wallet = Some(value);
        self
    }

    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    pub fn waas(mut self, value: WaasSigninInfo) -> Self {
        self.waas = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AuthSigninResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`authed_wallets`](AuthSigninResponseBuilder::authed_wallets)
    /// - [`token`](AuthSigninResponseBuilder::token)
    pub fn build(self) -> Result<AuthSigninResponse, BuildError> {
        Ok(AuthSigninResponse {
            authed_wallets: self
                .authed_wallets
                .ok_or_else(|| BuildError::missing_field("authed_wallets"))?,
            signin_wallet: self.signin_wallet,
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
            waas: self.waas,
        })
    }
}
