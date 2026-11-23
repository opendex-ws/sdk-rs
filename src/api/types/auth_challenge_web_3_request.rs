pub use crate::prelude::*;

/// Wallet, network, and signature-protocol information used to request a Web3 authentication challenge.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AuthChallengeWeb3Request {
    /// Wallet address for which the authentication challenge is requested.
    pub address: String,
    /// Chain on which the wallet address exists.
    pub chain: Chain,
    /// Optional chain identifier as a string. Omit it or set it to `null` to use the selected chain's default ID: `900` for `SOL` or `4663` for `RH`. When supplied, the value is trimmed and must parse to the selected chain's ID.
    #[serde(rename = "chainId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain_id: Option<String>,
    /// Optional domain or host associated with the challenge. A nonblank `Origin` header takes precedence. Otherwise, a nonblank value here is used; if neither is available, the request `Host` is used. The selected value is trimmed, trailing slashes are removed, URL hosts are extracted, and the result is lowercased. The request is rejected if no usable domain is available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// Signature protocol the wallet will use to sign the challenge.
    #[serde(rename = "signatureProtocol")]
    pub signature_protocol: SignatureProtocol,
}

impl AuthChallengeWeb3Request {
    pub fn builder() -> AuthChallengeWeb3RequestBuilder {
        <AuthChallengeWeb3RequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuthChallengeWeb3RequestBuilder {
    address: Option<String>,
    chain: Option<Chain>,
    chain_id: Option<String>,
    domain: Option<String>,
    signature_protocol: Option<SignatureProtocol>,
}

impl AuthChallengeWeb3RequestBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn chain_id(mut self, value: impl Into<String>) -> Self {
        self.chain_id = Some(value.into());
        self
    }

    pub fn domain(mut self, value: impl Into<String>) -> Self {
        self.domain = Some(value.into());
        self
    }

    pub fn signature_protocol(mut self, value: SignatureProtocol) -> Self {
        self.signature_protocol = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AuthChallengeWeb3Request`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](AuthChallengeWeb3RequestBuilder::address)
    /// - [`chain`](AuthChallengeWeb3RequestBuilder::chain)
    /// - [`signature_protocol`](AuthChallengeWeb3RequestBuilder::signature_protocol)
    pub fn build(self) -> Result<AuthChallengeWeb3Request, BuildError> {
        Ok(AuthChallengeWeb3Request {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            chain_id: self.chain_id,
            domain: self.domain,
            signature_protocol: self
                .signature_protocol
                .ok_or_else(|| BuildError::missing_field("signature_protocol"))?,
        })
    }
}
