pub use crate::prelude::*;

/// Fields that define the Sign-In with Solana (SIWS) message to verify. For managed challenge verification, `domain`, `address`, `chainId`, and `nonce` must reproduce the signed message and match the active challenge.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SiwsInput {
    /// Base58-encoded Solana wallet address identifying the signer. It must decode to exactly 32 bytes, match the address associated with the sign-in challenge, and be used unchanged in the signed SIWS message.
    pub address: String,
    /// Chain identifier included in the SIWS message, represented as a string.
    #[serde(rename = "chainId")]
    pub chain_id: String,
    /// Domain presented in the SIWS message. For managed challenge verification, its normalized host must match the active challenge domain; comparison is case-insensitive and ignores surrounding whitespace, a trailing slash, and URL scheme or port information.
    pub domain: String,
    /// Optional expiration value included verbatim in the signed SIWS message as `Expiration Time: <value>`. A non-empty string includes the field; `null`, omission, or an empty string omits it. The value is not parsed or enforced as a timestamp.
    #[serde(rename = "expirationTime")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_time: Option<String>,
    /// Optional issuance value for the SIWS message. A non-empty string is included verbatim as `Issued At: <value>`; `null`, omission, or an empty string omits the field. The value is treated as opaque text, so use the same value when signing and verifying.
    #[serde(rename = "issuedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issued_at: Option<String>,
    /// Nonce presented in the SIWS message. For managed challenge verification, send the nonce returned by the active challenge exactly; a mismatch is rejected, and the challenge cannot be reused after a verification attempt.
    pub nonce: String,
    /// Optional SIWS `Not Before` value. A non-empty string is included verbatim as the message’s `Not Before` field; `null`, omission, or an empty string omits the field. The value is not parsed or validated as a timestamp.
    #[serde(rename = "notBefore")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_before: Option<String>,
    /// Optional identifier included in the SIWS message. A non-empty string is rendered as a `Request ID: <value>` line; omission, `null`, or an empty string adds no line. Use the same value when signing and verifying so the reconstructed message matches the signed message.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Optional list of resource strings included verbatim in the SIWS message under a `Resources:` section, with one `- ` entry per item. `null`, omission, or an empty array omits the section; resource strings are not subject to additional format validation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources: Option<Vec<String>>,
    /// Optional human-readable statement included in the signed SIWS message. A non-empty value must not contain newline characters; `null`, omission, or an empty string omits the statement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement: Option<String>,
    /// Optional URI included in the SIWS message. When provided, it must be valid, contain a host matching the sign-in challenge domain, and be non-empty; `null` or omission leaves it out of the signed message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
    /// Optional SIWS protocol version. If provided, it must be the string `"1"`; `null` or omission leaves the Version line out of the signed message and does not select a default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

impl SiwsInput {
    pub fn builder() -> SiwsInputBuilder {
        <SiwsInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SiwsInputBuilder {
    address: Option<String>,
    chain_id: Option<String>,
    domain: Option<String>,
    expiration_time: Option<String>,
    issued_at: Option<String>,
    nonce: Option<String>,
    not_before: Option<String>,
    request_id: Option<String>,
    resources: Option<Vec<String>>,
    statement: Option<String>,
    uri: Option<String>,
    version: Option<String>,
}

impl SiwsInputBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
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

    pub fn expiration_time(mut self, value: impl Into<String>) -> Self {
        self.expiration_time = Some(value.into());
        self
    }

    pub fn issued_at(mut self, value: impl Into<String>) -> Self {
        self.issued_at = Some(value.into());
        self
    }

    pub fn nonce(mut self, value: impl Into<String>) -> Self {
        self.nonce = Some(value.into());
        self
    }

    pub fn not_before(mut self, value: impl Into<String>) -> Self {
        self.not_before = Some(value.into());
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn resources(mut self, value: Vec<String>) -> Self {
        self.resources = Some(value);
        self
    }

    pub fn statement(mut self, value: impl Into<String>) -> Self {
        self.statement = Some(value.into());
        self
    }

    pub fn uri(mut self, value: impl Into<String>) -> Self {
        self.uri = Some(value.into());
        self
    }

    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SiwsInput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](SiwsInputBuilder::address)
    /// - [`chain_id`](SiwsInputBuilder::chain_id)
    /// - [`domain`](SiwsInputBuilder::domain)
    /// - [`nonce`](SiwsInputBuilder::nonce)
    pub fn build(self) -> Result<SiwsInput, BuildError> {
        Ok(SiwsInput {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain_id: self
                .chain_id
                .ok_or_else(|| BuildError::missing_field("chain_id"))?,
            domain: self
                .domain
                .ok_or_else(|| BuildError::missing_field("domain"))?,
            expiration_time: self.expiration_time,
            issued_at: self.issued_at,
            nonce: self
                .nonce
                .ok_or_else(|| BuildError::missing_field("nonce"))?,
            not_before: self.not_before,
            request_id: self.request_id,
            resources: self.resources,
            statement: self.statement,
            uri: self.uri,
            version: self.version,
        })
    }
}
