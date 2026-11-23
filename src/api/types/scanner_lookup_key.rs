pub use crate::prelude::*;

/// Identifies a scanner lookup by selecting a chain and a token or trading-pair address.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ScannerLookupKey {
    /// Chain associated with the lookup address, such as SOL or RH.
    pub chain: Chain,
    /// address of the token or trading pair to look up on the selected chain. Use a base58 Solana address for SOL, or a lowercase `0x`-prefixed 40-hex-character address for RH. An unmatched address produces no lookup item.
    #[serde(rename = "tokenOrPairAddress")]
    pub token_or_pair_address: Address,
}

impl ScannerLookupKey {
    pub fn builder() -> ScannerLookupKeyBuilder {
        <ScannerLookupKeyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerLookupKeyBuilder {
    chain: Option<Chain>,
    token_or_pair_address: Option<Address>,
}

impl ScannerLookupKeyBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn token_or_pair_address(mut self, value: Address) -> Self {
        self.token_or_pair_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerLookupKey`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](ScannerLookupKeyBuilder::chain)
    /// - [`token_or_pair_address`](ScannerLookupKeyBuilder::token_or_pair_address)
    pub fn build(self) -> Result<ScannerLookupKey, BuildError> {
        Ok(ScannerLookupKey {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            token_or_pair_address: self
                .token_or_pair_address
                .ok_or_else(|| BuildError::missing_field("token_or_pair_address"))?,
        })
    }
}
