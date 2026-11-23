pub use crate::prelude::*;

/// SIWS payload for Solana wallet sign-in, containing the wallet account, the exact message signed, and its corresponding signature. `signatureType` may be omitted or `null`; when provided, it must be `ed25519` (case-insensitive).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SiwsOutput {
    /// Account associated with the signed message, represented by an address, a public key, or both, according to `SiwsAccount`.
    pub account: SiwsAccount,
    /// Signature produced by the account for `signedMessage`. It may be encoded as hexadecimal, base58, base64, a byte array, or an object with numeric byte keys.
    pub signature: SiwsBytes,
    /// Optional SIWS signature-type identifier. When provided, it must be `ed25519` (case-insensitive); omit it or set it to `null` when no signature type is supplied.
    #[serde(rename = "signatureType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature_type: Option<String>,
    /// Exact message signed by the account. It may be provided as raw UTF-8 text, an encoded byte string, a byte array, or an object with numeric byte keys.
    #[serde(rename = "signedMessage")]
    pub signed_message: SiwsMessageBytes,
}

impl SiwsOutput {
    pub fn builder() -> SiwsOutputBuilder {
        <SiwsOutputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SiwsOutputBuilder {
    account: Option<SiwsAccount>,
    signature: Option<SiwsBytes>,
    signature_type: Option<String>,
    signed_message: Option<SiwsMessageBytes>,
}

impl SiwsOutputBuilder {
    pub fn account(mut self, value: SiwsAccount) -> Self {
        self.account = Some(value);
        self
    }

    pub fn signature(mut self, value: SiwsBytes) -> Self {
        self.signature = Some(value);
        self
    }

    pub fn signature_type(mut self, value: impl Into<String>) -> Self {
        self.signature_type = Some(value.into());
        self
    }

    pub fn signed_message(mut self, value: SiwsMessageBytes) -> Self {
        self.signed_message = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SiwsOutput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account`](SiwsOutputBuilder::account)
    /// - [`signature`](SiwsOutputBuilder::signature)
    /// - [`signed_message`](SiwsOutputBuilder::signed_message)
    pub fn build(self) -> Result<SiwsOutput, BuildError> {
        Ok(SiwsOutput {
            account: self
                .account
                .ok_or_else(|| BuildError::missing_field("account"))?,
            signature: self
                .signature
                .ok_or_else(|| BuildError::missing_field("signature"))?,
            signature_type: self.signature_type,
            signed_message: self
                .signed_message
                .ok_or_else(|| BuildError::missing_field("signed_message"))?,
        })
    }
}
