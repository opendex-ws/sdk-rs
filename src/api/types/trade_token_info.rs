pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradeTokenInfo {
    #[serde(default)]
    pub address: Address,
    #[serde(default)]
    pub decimals: i64,
    #[serde(rename = "imageUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub symbol: String,
}

impl TradeTokenInfo {
    pub fn builder() -> TradeTokenInfoBuilder {
        <TradeTokenInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeTokenInfoBuilder {
    address: Option<Address>,
    decimals: Option<i64>,
    image_url: Option<String>,
    name: Option<String>,
    symbol: Option<String>,
}

impl TradeTokenInfoBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn decimals(mut self, value: i64) -> Self {
        self.decimals = Some(value);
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

    /// Consumes the builder and constructs a [`TradeTokenInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](TradeTokenInfoBuilder::address)
    /// - [`decimals`](TradeTokenInfoBuilder::decimals)
    /// - [`name`](TradeTokenInfoBuilder::name)
    /// - [`symbol`](TradeTokenInfoBuilder::symbol)
    pub fn build(self) -> Result<TradeTokenInfo, BuildError> {
        Ok(TradeTokenInfo {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            decimals: self
                .decimals
                .ok_or_else(|| BuildError::missing_field("decimals"))?,
            image_url: self.image_url,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            symbol: self
                .symbol
                .ok_or_else(|| BuildError::missing_field("symbol"))?,
        })
    }
}
