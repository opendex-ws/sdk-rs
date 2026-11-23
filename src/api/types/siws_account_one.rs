pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SiwsAccountOne {
    /// Optional wallet address identifying the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Public-key bytes identifying the signing Solana account, encoded as a `SiwsBytes` value: a 0x-prefixed hexadecimal, base58, or base64 string; an array of integers from 0 through 255; or an object with contiguous numeric keys starting at 0. Required in the public-key form; `address` may also be supplied. When used as the SIWS account identifier, the decoded bytes must be exactly 32 bytes and correspond to the expected Solana address.
    #[serde(rename = "publicKey")]
    pub public_key: SiwsBytes,
}

impl SiwsAccountOne {
    pub fn builder() -> SiwsAccountOneBuilder {
        <SiwsAccountOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SiwsAccountOneBuilder {
    address: Option<String>,
    public_key: Option<SiwsBytes>,
}

impl SiwsAccountOneBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn public_key(mut self, value: SiwsBytes) -> Self {
        self.public_key = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SiwsAccountOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`public_key`](SiwsAccountOneBuilder::public_key)
    pub fn build(self) -> Result<SiwsAccountOne, BuildError> {
        Ok(SiwsAccountOne {
            address: self.address,
            public_key: self
                .public_key
                .ok_or_else(|| BuildError::missing_field("public_key"))?,
        })
    }
}
