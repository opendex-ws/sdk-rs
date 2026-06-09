pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WalletResponse {
    #[serde(default)]
    pub address: Address,
    #[serde(default)]
    pub balances: Vec<WalletBalance>,
    pub chain: SupportedChainName,
    #[serde(rename = "isActive")]
    #[serde(default)]
    pub is_active: bool,
    #[serde(rename = "isSelected")]
    #[serde(default)]
    pub is_selected: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "totalValueUsd")]
    #[serde(default)]
    pub total_value_usd: StringEncodedDecimal,
    pub r#type: WalletType,
}

impl WalletResponse {
    pub fn builder() -> WalletResponseBuilder {
        <WalletResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletResponseBuilder {
    address: Option<Address>,
    balances: Option<Vec<WalletBalance>>,
    chain: Option<SupportedChainName>,
    is_active: Option<bool>,
    is_selected: Option<bool>,
    name: Option<String>,
    total_value_usd: Option<StringEncodedDecimal>,
    r#type: Option<WalletType>,
}

impl WalletResponseBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn balances(mut self, value: Vec<WalletBalance>) -> Self {
        self.balances = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn is_active(mut self, value: bool) -> Self {
        self.is_active = Some(value);
        self
    }

    pub fn is_selected(mut self, value: bool) -> Self {
        self.is_selected = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn total_value_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.total_value_usd = Some(value);
        self
    }

    pub fn r#type(mut self, value: WalletType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](WalletResponseBuilder::address)
    /// - [`balances`](WalletResponseBuilder::balances)
    /// - [`chain`](WalletResponseBuilder::chain)
    /// - [`is_active`](WalletResponseBuilder::is_active)
    /// - [`is_selected`](WalletResponseBuilder::is_selected)
    /// - [`total_value_usd`](WalletResponseBuilder::total_value_usd)
    /// - [`r#type`](WalletResponseBuilder::r#type)
    pub fn build(self) -> Result<WalletResponse, BuildError> {
        Ok(WalletResponse {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            balances: self
                .balances
                .ok_or_else(|| BuildError::missing_field("balances"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            is_active: self
                .is_active
                .ok_or_else(|| BuildError::missing_field("is_active"))?,
            is_selected: self
                .is_selected
                .ok_or_else(|| BuildError::missing_field("is_selected"))?,
            name: self.name,
            total_value_usd: self
                .total_value_usd
                .ok_or_else(|| BuildError::missing_field("total_value_usd"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
