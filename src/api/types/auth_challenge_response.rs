pub use crate::prelude::*;

/// Response containing the server-generated data needed to complete a Web3 wallet sign-in challenge.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AuthChallengeResponse {
    /// Normalized wallet address associated with the challenge. The signature must authenticate this address; EVM addresses are lowercase, while Solana addresses retain their base58 form.
    pub address: String,
    /// Canonical decimal chain identifier, returned as a string: `900` for Solana or `4663` for RH. Use the same identifier when completing Web3 sign-in.
    #[serde(rename = "chainId")]
    pub chain_id: String,
    /// Identifier for the stored, one-time Web3 challenge, when provided. Send it unchanged as `web3.challengeId` when completing the challenge; omission or `null` means no separate identifier was returned.
    #[serde(rename = "challengeId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub challenge_id: Option<String>,
    /// Normalized host or domain bound to the challenge and its signed message. The request `Origin` takes precedence over the supplied Web3 domain and `Host`; URL domains are normalized to lowercase host names without a trailing slash. Use the same domain context when completing Web3 sign-in.
    pub domain: String,
    /// Unix timestamp in seconds when the stored Web3 challenge expires; omission or `null` means no expiration timestamp was returned. Sign-in at or after this time is rejected.
    #[serde(rename = "expiresAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<i64>,
    /// Unix timestamp in seconds when the stored Web3 challenge was issued; omission or `null` means no issuance timestamp was returned.
    #[serde(rename = "issuedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issued_at: Option<i64>,
    /// Exact message that the wallet must sign for this authentication attempt. Do not modify it before signing.
    pub message: String,
    /// Lowercase hexadecimal SHA-256 digest of the exact challenge `message`, when provided. Omission or `null` means no message hash was returned.
    #[serde(rename = "messageHash")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_hash: Option<String>,
    /// Authentication method for this challenge. This endpoint creates Web3 wallet-signature challenges, so the value is always `web3`.
    pub method: SigninMethod,
    /// Opaque nonce associated with the Web3 challenge. Use it when the selected signing protocol requires one, and always sign the exact returned `message`; omission or `null` means no nonce was returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce: Option<String>,
    /// UUID of the organization to which the challenge is bound. Complete authentication under the same organization context.
    #[serde(rename = "orgId")]
    pub org_id: String,
}

impl AuthChallengeResponse {
    pub fn builder() -> AuthChallengeResponseBuilder {
        <AuthChallengeResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuthChallengeResponseBuilder {
    address: Option<String>,
    chain_id: Option<String>,
    challenge_id: Option<String>,
    domain: Option<String>,
    expires_at: Option<i64>,
    issued_at: Option<i64>,
    message: Option<String>,
    message_hash: Option<String>,
    method: Option<SigninMethod>,
    nonce: Option<String>,
    org_id: Option<String>,
}

impl AuthChallengeResponseBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn chain_id(mut self, value: impl Into<String>) -> Self {
        self.chain_id = Some(value.into());
        self
    }

    pub fn challenge_id(mut self, value: impl Into<String>) -> Self {
        self.challenge_id = Some(value.into());
        self
    }

    pub fn domain(mut self, value: impl Into<String>) -> Self {
        self.domain = Some(value.into());
        self
    }

    pub fn expires_at(mut self, value: i64) -> Self {
        self.expires_at = Some(value);
        self
    }

    pub fn issued_at(mut self, value: i64) -> Self {
        self.issued_at = Some(value);
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn message_hash(mut self, value: impl Into<String>) -> Self {
        self.message_hash = Some(value.into());
        self
    }

    pub fn method(mut self, value: SigninMethod) -> Self {
        self.method = Some(value);
        self
    }

    pub fn nonce(mut self, value: impl Into<String>) -> Self {
        self.nonce = Some(value.into());
        self
    }

    pub fn org_id(mut self, value: impl Into<String>) -> Self {
        self.org_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AuthChallengeResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](AuthChallengeResponseBuilder::address)
    /// - [`chain_id`](AuthChallengeResponseBuilder::chain_id)
    /// - [`domain`](AuthChallengeResponseBuilder::domain)
    /// - [`message`](AuthChallengeResponseBuilder::message)
    /// - [`method`](AuthChallengeResponseBuilder::method)
    /// - [`org_id`](AuthChallengeResponseBuilder::org_id)
    pub fn build(self) -> Result<AuthChallengeResponse, BuildError> {
        Ok(AuthChallengeResponse {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain_id: self
                .chain_id
                .ok_or_else(|| BuildError::missing_field("chain_id"))?,
            challenge_id: self.challenge_id,
            domain: self
                .domain
                .ok_or_else(|| BuildError::missing_field("domain"))?,
            expires_at: self.expires_at,
            issued_at: self.issued_at,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
            message_hash: self.message_hash,
            method: self
                .method
                .ok_or_else(|| BuildError::missing_field("method"))?,
            nonce: self.nonce,
            org_id: self
                .org_id
                .ok_or_else(|| BuildError::missing_field("org_id"))?,
        })
    }
}
