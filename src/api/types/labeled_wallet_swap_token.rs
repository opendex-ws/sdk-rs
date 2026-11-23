pub use crate::prelude::*;

/// The token that was traded.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LabeledWalletSwapToken {
    /// address. Format depends on chain: base58 for Solana, hex 0x-prefixed for EVM chains.
    pub address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Pair the swap executed against.
    #[serde(rename = "pairAddress")]
    pub pair_address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
}

impl LabeledWalletSwapToken {
    pub fn builder() -> LabeledWalletSwapTokenBuilder {
        <LabeledWalletSwapTokenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LabeledWalletSwapTokenBuilder {
    address: Option<String>,
    name: Option<String>,
    pair_address: Option<String>,
    symbol: Option<String>,
}

impl LabeledWalletSwapTokenBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    pub fn symbol(mut self, value: impl Into<String>) -> Self {
        self.symbol = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`LabeledWalletSwapToken`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](LabeledWalletSwapTokenBuilder::address)
    /// - [`pair_address`](LabeledWalletSwapTokenBuilder::pair_address)
    pub fn build(self) -> Result<LabeledWalletSwapToken, BuildError> {
        Ok(LabeledWalletSwapToken {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            name: self.name,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            symbol: self.symbol,
        })
    }
}
