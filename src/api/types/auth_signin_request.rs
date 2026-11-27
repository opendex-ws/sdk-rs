pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AuthSigninRequest {
    /// Do not send a non-`null` affiliate user identifier; this endpoint rejects it with HTTP 400. Omission and an explicit `null` are accepted.
    #[serde(rename = "affiliateUserId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub affiliate_user_id: Option<String>,
    /// Client X25519 ephemeral public key used to request recovery material when WaaS must provision missing managed wallets. Send a 32-byte key encoded as standard base64 or `0x`-prefixed hexadecimal; omission or `null` means recovery is not requested.
    #[serde(rename = "clientEphemeralPubkey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_ephemeral_pubkey: Option<String>,
    /// Client extension identifier for `web3` sign-in. When supplied, it is propagated with the authentication request; omission or `null` sends no identifier. This field is ignored for `partner_jwt`, whose extension identifier comes from the trusted partner identity.
    #[serde(rename = "extensionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extension_id: Option<String>,
    /// Optional client fingerprint value. Sign-in does not use or validate it; omission and `null` have the same effect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
    /// Authentication method: use `web3` with the `web3` payload and a wallet signature, or `partner_jwt` with the `partnerJwt` payload.
    pub method: SigninMethod,
    /// Partner sign-in payload. When `method` is `partner_jwt`, send a non-`null` object, normally `{}`; omission or `null` is rejected. The partner identity comes from trusted request headers. When another method is selected, this field may be omitted or set to `null`.
    #[serde(rename = "partnerJwt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partner_jwt: Option<PartnerJwtSigninRequest>,
    /// Web3 wallet-signature authentication payload. When `method` is `web3`, provide a non-`null` `web3` object containing the challenge and signature data; omission or `null` is rejected. The challenge is consumed and validated against the request and signature data. When another method is selected, this payload is not used and may be omitted or set to `null`.
    #[serde(rename = "web3")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub web_3: Option<Web3SigninRequest>,
}

impl AuthSigninRequest {
    pub fn builder() -> AuthSigninRequestBuilder {
        <AuthSigninRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuthSigninRequestBuilder {
    affiliate_user_id: Option<String>,
    client_ephemeral_pubkey: Option<String>,
    extension_id: Option<String>,
    fingerprint: Option<String>,
    method: Option<SigninMethod>,
    partner_jwt: Option<PartnerJwtSigninRequest>,
    web_3: Option<Web3SigninRequest>,
}

impl AuthSigninRequestBuilder {
    pub fn affiliate_user_id(mut self, value: impl Into<String>) -> Self {
        self.affiliate_user_id = Some(value.into());
        self
    }

    pub fn client_ephemeral_pubkey(mut self, value: impl Into<String>) -> Self {
        self.client_ephemeral_pubkey = Some(value.into());
        self
    }

    pub fn extension_id(mut self, value: impl Into<String>) -> Self {
        self.extension_id = Some(value.into());
        self
    }

    pub fn fingerprint(mut self, value: impl Into<String>) -> Self {
        self.fingerprint = Some(value.into());
        self
    }

    pub fn method(mut self, value: SigninMethod) -> Self {
        self.method = Some(value);
        self
    }

    pub fn partner_jwt(mut self, value: PartnerJwtSigninRequest) -> Self {
        self.partner_jwt = Some(value);
        self
    }

    pub fn web_3(mut self, value: Web3SigninRequest) -> Self {
        self.web_3 = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AuthSigninRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`method`](AuthSigninRequestBuilder::method)
    pub fn build(self) -> Result<AuthSigninRequest, BuildError> {
        Ok(AuthSigninRequest {
            affiliate_user_id: self.affiliate_user_id,
            client_ephemeral_pubkey: self.client_ephemeral_pubkey,
            extension_id: self.extension_id,
            fingerprint: self.fingerprint,
            method: self.method.ok_or_else(|| BuildError::missing_field("method"))?,
            partner_jwt: self.partner_jwt,
            web_3: self.web_3,
        })
    }
}

