pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenCallToken {
    #[serde(default)]
    pub address: Address,
    #[serde(default)]
    pub decimals: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub symbol: String,
}

impl TokenCallToken {
    pub fn builder() -> TokenCallTokenBuilder {
        <TokenCallTokenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenCallTokenBuilder {
    address: Option<Address>,
    decimals: Option<i64>,
    name: Option<String>,
    symbol: Option<String>,
}

impl TokenCallTokenBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn decimals(mut self, value: i64) -> Self {
        self.decimals = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn symbol(mut self, value: impl Into<String>) -> Self {
        self.symbol = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenCallToken`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](TokenCallTokenBuilder::address)
    /// - [`decimals`](TokenCallTokenBuilder::decimals)
    /// - [`name`](TokenCallTokenBuilder::name)
    /// - [`symbol`](TokenCallTokenBuilder::symbol)
    pub fn build(self) -> Result<TokenCallToken, BuildError> {
        Ok(TokenCallToken {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            decimals: self
                .decimals
                .ok_or_else(|| BuildError::missing_field("decimals"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            symbol: self
                .symbol
                .ok_or_else(|| BuildError::missing_field("symbol"))?,
        })
    }
}
