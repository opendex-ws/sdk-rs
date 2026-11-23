pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SiwsAccountZero {
    /// Base58-encoded 32-byte Solana wallet address identifying the signing account. The value is trimmed before decoding and must decode to 32 bytes. Required in this form; `publicKey` may also be supplied. During SIWS verification, either a matching address or a matching supplied public key can identify the expected account.
    pub address: String,
    /// Optional public key identifying the account, encoded using the `SiwsBytes` format.
    #[serde(rename = "publicKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_key: Option<SiwsBytes>,
}

impl SiwsAccountZero {
    pub fn builder() -> SiwsAccountZeroBuilder {
        <SiwsAccountZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SiwsAccountZeroBuilder {
    address: Option<String>,
    public_key: Option<SiwsBytes>,
}

impl SiwsAccountZeroBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn public_key(mut self, value: SiwsBytes) -> Self {
        self.public_key = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SiwsAccountZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](SiwsAccountZeroBuilder::address)
    pub fn build(self) -> Result<SiwsAccountZero, BuildError> {
        Ok(SiwsAccountZero {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            public_key: self.public_key,
        })
    }
}
