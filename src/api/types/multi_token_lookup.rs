pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct MultiTokenLookup {
    #[serde(default)]
    pub address: String,
    pub chain: SupportedChainName,
}

impl MultiTokenLookup {
    pub fn builder() -> MultiTokenLookupBuilder {
        <MultiTokenLookupBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MultiTokenLookupBuilder {
    address: Option<String>,
    chain: Option<SupportedChainName>,
}

impl MultiTokenLookupBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MultiTokenLookup`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](MultiTokenLookupBuilder::address)
    /// - [`chain`](MultiTokenLookupBuilder::chain)
    pub fn build(self) -> Result<MultiTokenLookup, BuildError> {
        Ok(MultiTokenLookup {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
        })
    }
}
