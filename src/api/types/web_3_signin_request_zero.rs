pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Web3SigninRequestZero {
    /// Wallet address that produced the signature.
    pub address: String,
    /// Chain for the wallet signature: SOL or RH.
    pub chain: Chain,
    /// Optional decimal chain ID as a string. Surrounding whitespace is ignored, and the value must parse as an integer matching the selected chain; for this Solana SIWS branch, it must be `900`. If `null` or omitted, the selected chain’s expected ID is used. Sign-in is rejected for a non-integer or mismatched value. Supported chain IDs are SOL `900` and RH `4663`.
    #[serde(rename = "chainId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain_id: Option<String>,
    /// Identifier of the sign-in challenge being completed.
    #[serde(rename = "challengeId")]
    pub challenge_id: String,
    /// Domain associated with the signed sign-in message. A nonblank `Origin` request header takes precedence; otherwise, a supplied nonblank value takes precedence over `Host`. The selected value is normalized by trimming whitespace, removing trailing slashes, extracting a URL host when applicable, and lowercasing it before case-insensitive comparison with the challenge domain. Sign-in is rejected if no value is available or the normalized values do not match.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// Message text signed for the specified sign-in challenge.
    pub message: String,
    /// Wallet signature proving that the wallet signed the message.
    pub signature: String,
    /// Signature format used by this branch; it must be `solana_siws`.
    #[serde(rename = "signatureProtocol")]
    pub signature_protocol: Web3SigninRequestZeroSignatureProtocol,
    /// Structured Sign-In with Solana input corresponding to the signed message.
    #[serde(rename = "siwsInput")]
    pub siws_input: SiwsInput,
    /// Structured Sign-In with Solana output containing the signed message and signature data.
    #[serde(rename = "siwsOutput")]
    pub siws_output: SiwsOutput,
}

impl Web3SigninRequestZero {
    pub fn builder() -> Web3SigninRequestZeroBuilder {
        <Web3SigninRequestZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct Web3SigninRequestZeroBuilder {
    address: Option<String>,
    chain: Option<Chain>,
    chain_id: Option<String>,
    challenge_id: Option<String>,
    domain: Option<String>,
    message: Option<String>,
    signature: Option<String>,
    signature_protocol: Option<Web3SigninRequestZeroSignatureProtocol>,
    siws_input: Option<SiwsInput>,
    siws_output: Option<SiwsOutput>,
}

impl Web3SigninRequestZeroBuilder {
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

    pub fn signature_protocol(mut self, value: Web3SigninRequestZeroSignatureProtocol) -> Self {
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

    /// Consumes the builder and constructs a [`Web3SigninRequestZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](Web3SigninRequestZeroBuilder::address)
    /// - [`chain`](Web3SigninRequestZeroBuilder::chain)
    /// - [`challenge_id`](Web3SigninRequestZeroBuilder::challenge_id)
    /// - [`message`](Web3SigninRequestZeroBuilder::message)
    /// - [`signature`](Web3SigninRequestZeroBuilder::signature)
    /// - [`signature_protocol`](Web3SigninRequestZeroBuilder::signature_protocol)
    /// - [`siws_input`](Web3SigninRequestZeroBuilder::siws_input)
    /// - [`siws_output`](Web3SigninRequestZeroBuilder::siws_output)
    pub fn build(self) -> Result<Web3SigninRequestZero, BuildError> {
        Ok(Web3SigninRequestZero {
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
            siws_input: self
                .siws_input
                .ok_or_else(|| BuildError::missing_field("siws_input"))?,
            siws_output: self
                .siws_output
                .ok_or_else(|| BuildError::missing_field("siws_output"))?,
        })
    }
}
