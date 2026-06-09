pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenInfo {
    #[serde(default)]
    pub address: Address,
    #[serde(default)]
    pub decimals: i64,
    #[serde(rename = "devAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dev_address: Option<String>,
    #[serde(rename = "imageUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub symbol: String,
}

impl TokenInfo {
    pub fn builder() -> TokenInfoBuilder {
        <TokenInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenInfoBuilder {
    address: Option<Address>,
    decimals: Option<i64>,
    dev_address: Option<String>,
    image_url: Option<String>,
    name: Option<String>,
    symbol: Option<String>,
}

impl TokenInfoBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn decimals(mut self, value: i64) -> Self {
        self.decimals = Some(value);
        self
    }

    pub fn dev_address(mut self, value: impl Into<String>) -> Self {
        self.dev_address = Some(value.into());
        self
    }

    pub fn image_url(mut self, value: impl Into<String>) -> Self {
        self.image_url = Some(value.into());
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

    /// Consumes the builder and constructs a [`TokenInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](TokenInfoBuilder::address)
    /// - [`decimals`](TokenInfoBuilder::decimals)
    /// - [`name`](TokenInfoBuilder::name)
    /// - [`symbol`](TokenInfoBuilder::symbol)
    pub fn build(self) -> Result<TokenInfo, BuildError> {
        Ok(TokenInfo {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            decimals: self
                .decimals
                .ok_or_else(|| BuildError::missing_field("decimals"))?,
            dev_address: self.dev_address,
            image_url: self.image_url,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            symbol: self
                .symbol
                .ok_or_else(|| BuildError::missing_field("symbol"))?,
        })
    }
}
