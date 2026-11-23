pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Web3SigninRequestOne {
    /// Wallet address that produced the signature.
    pub address: String,
    /// Chain for the wallet signature, such as SOL or RH.
    pub chain: Chain,
    /// Optional chain ID as a base-10 integer encoded as a string. Surrounding whitespace is trimmed before parsing, and the value must match the selected chain: SOL=900 or RH=4663. If omitted or `null`, the selected chain's ID is used; non-integer or mismatched values are rejected.
    #[serde(rename = "chainId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain_id: Option<String>,
    /// Identifier of the sign-in challenge being completed.
    #[serde(rename = "challengeId")]
    pub challenge_id: String,
    /// Optional domain associated with the sign-in challenge. A non-empty Origin header takes precedence; otherwise this value is used, with the request Host as the fallback when both are omitted or `null`. The selected domain is normalized before comparison with the challenge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// Exact message text associated with the challenge and signed by the wallet.
    pub message: String,
    /// Wallet signature proving that the wallet signed the supplied message.
    pub signature: String,
    /// Signature format used for this request: evm_personal_sign or solana_legacy.
    #[serde(rename = "signatureProtocol")]
    pub signature_protocol: Web3SigninRequestOneSignatureProtocol,
    /// Ignored and may be omitted for evm_personal_sign and solana_legacy. For solana_siws, this structured SIWS input is required: domain, address, nonce, and `chainId` must be present and match the challenge; `chainId` must be mainnet, solana:mainnet, or 900. If provided, version must be 1, statement must not contain newlines, and uri must be a valid URL for the challenge domain. The SIWS message built from this input must equal the top-level message.
    #[serde(rename = "siwsInput")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub siws_input: Option<SiwsInput>,
    /// Ignored and may be omitted for evm_personal_sign and solana_legacy. For solana_siws, this structured SIWS output is required: account must identify the requested wallet, `signedMessage` must decode to the exact signed message, and signature must represent the same bytes as the top-level signature. If supplied, `signatureType` must be ed25519, case-insensitively.
    #[serde(rename = "siwsOutput")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub siws_output: Option<SiwsOutput>,
}

impl Web3SigninRequestOne {
    pub fn builder() -> Web3SigninRequestOneBuilder {
        <Web3SigninRequestOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct Web3SigninRequestOneBuilder {
    address: Option<String>,
    chain: Option<Chain>,
    chain_id: Option<String>,
    challenge_id: Option<String>,
    domain: Option<String>,
    message: Option<String>,
    signature: Option<String>,
    signature_protocol: Option<Web3SigninRequestOneSignatureProtocol>,
    siws_input: Option<SiwsInput>,
    siws_output: Option<SiwsOutput>,
}

impl Web3SigninRequestOneBuilder {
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

    pub fn challenge_id(mut self, value: impl Into<String>) -> Self {
        self.challenge_id = Some(value.into());
        self
    }

    pub fn domain(mut self, value: impl Into<String>) -> Self {
        self.domain = Some(value.into());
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

    pub fn signature_protocol(mut self, value: Web3SigninRequestOneSignatureProtocol) -> Self {
        self.signature_protocol = Some(value);
        self
    }

    pub fn siws_input(mut self, value: SiwsInput) -> Self {
        self.siws_input = Some(value);
        self
    }

    pub fn siws_output(mut self, value: SiwsOutput) -> Self {
        self.siws_output = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Web3SigninRequestOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](Web3SigninRequestOneBuilder::address)
    /// - [`chain`](Web3SigninRequestOneBuilder::chain)
    /// - [`challenge_id`](Web3SigninRequestOneBuilder::challenge_id)
    /// - [`message`](Web3SigninRequestOneBuilder::message)
    /// - [`signature`](Web3SigninRequestOneBuilder::signature)
    /// - [`signature_protocol`](Web3SigninRequestOneBuilder::signature_protocol)
    pub fn build(self) -> Result<Web3SigninRequestOne, BuildError> {
        Ok(Web3SigninRequestOne {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            chain_id: self.chain_id,
            challenge_id: self
                .challenge_id
                .ok_or_else(|| BuildError::missing_field("challenge_id"))?,
            domain: self.domain,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
            signature: self
                .signature
                .ok_or_else(|| BuildError::missing_field("signature"))?,
            signature_protocol: self
                .signature_protocol
                .ok_or_else(|| BuildError::missing_field("signature_protocol"))?,
            siws_input: self.siws_input,
            siws_output: self.siws_output,
        })
    }
}
