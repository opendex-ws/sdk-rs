pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Token {
    #[serde(default)]
    pub address: Address,
    #[serde(rename = "chainId")]
    pub chain_id: SupportedChainId,
    #[serde(default)]
    pub decimals: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub symbol: String,
}

impl Token {
    pub fn builder() -> TokenBuilder {
        <TokenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenBuilder {
    address: Option<Address>,
    chain_id: Option<SupportedChainId>,
    decimals: Option<i64>,
    name: Option<String>,
    symbol: Option<String>,
}

impl TokenBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn chain_id(mut self, value: SupportedChainId) -> Self {
        self.chain_id = Some(value);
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

    /// Consumes the builder and constructs a [`Token`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](TokenBuilder::address)
    /// - [`chain_id`](TokenBuilder::chain_id)
    /// - [`decimals`](TokenBuilder::decimals)
    /// - [`name`](TokenBuilder::name)
    /// - [`symbol`](TokenBuilder::symbol)
    pub fn build(self) -> Result<Token, BuildError> {
        Ok(Token {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain_id: self
                .chain_id
                .ok_or_else(|| BuildError::missing_field("chain_id"))?,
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
