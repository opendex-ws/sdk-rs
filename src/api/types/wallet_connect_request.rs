pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WalletConnectRequest {
    /// wallet address to connect.
    pub address: Address,
    /// Challenge identifier returned by managed authentication. Submit it unchanged with the matching `message`, address, and signature. It must be valid, unexpired, and unused; a consumed identifier cannot be reused. Omitted or `null` values become empty and fail managed login. This field is ignored when requesting a challenge and is not used by legacy authentication; legacy challenge responses omit it.
    #[serde(rename = "challengeId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub challenge_id: Option<String>,
    /// Identifier of the wallet extension passed to the authentication provider during signed login. It is ignored for challenge requests; in the legacy Solana login flow, `null` or omission is passed as an empty string.
    #[serde(rename = "extensionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extension_id: Option<String>,
    /// Challenge message to sign and return unchanged for managed signed login. Omitted or `null` values become empty and fail verification because the message must match the issued challenge. This field is ignored when requesting a challenge and is not used by legacy authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Wallet signature used for signed login. It is ignored when requesting a challenge; otherwise, it must be non-`null` or the request fails with a bad-request error. For managed authentication, it must verify the submitted `message` for the specified address and matching `challengeId`; legacy authentication defines its accepted signature encoding and validation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    /// Selects the authentication step and defaults to `false`. Set it to `true` to request a Solana wallet-signing challenge with an address-only body; sign the returned `message` and submit that exact message, its `challengeId`, and the signature in a subsequent request with this parameter omitted or set to `false` to receive a JWT token.
    #[serde(rename = "requestChallenge")]
    #[serde(skip_serializing)]
    pub request_challenge: Option<bool>,
}

impl WalletConnectRequest {
    pub fn builder() -> WalletConnectRequestBuilder {
        <WalletConnectRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletConnectRequestBuilder {
    address: Option<Address>,
    challenge_id: Option<String>,
    extension_id: Option<String>,
    message: Option<String>,
    signature: Option<String>,
    request_challenge: Option<bool>,
}

impl WalletConnectRequestBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn challenge_id(mut self, value: impl Into<String>) -> Self {
        self.challenge_id = Some(value.into());
        self
    }

    pub fn extension_id(mut self, value: impl Into<String>) -> Self {
        self.extension_id = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn signature(mut self, value: impl Into<String>) -> Self {
        self.signature = Some(value.into());
        self
    }

    pub fn request_challenge(mut self, value: bool) -> Self {
        self.request_challenge = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletConnectRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](WalletConnectRequestBuilder::address)
    pub fn build(self) -> Result<WalletConnectRequest, BuildError> {
        Ok(WalletConnectRequest {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            challenge_id: self.challenge_id,
            extension_id: self.extension_id,
            message: self.message,
            signature: self.signature,
            request_challenge: self.request_challenge,
        })
    }
}
