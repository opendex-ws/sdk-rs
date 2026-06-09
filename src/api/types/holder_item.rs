pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct HolderItem {
    #[serde(default)]
    pub address: Address,
    #[serde(default)]
    pub balance: StringEncodedDecimal,
    #[serde(rename = "balanceUsd")]
    #[serde(default)]
    pub balance_usd: StringEncodedDecimal,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default)]
    pub pct: StringEncodedDecimal,
}

impl HolderItem {
    pub fn builder() -> HolderItemBuilder {
        <HolderItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct HolderItemBuilder {
    address: Option<Address>,
    balance: Option<StringEncodedDecimal>,
    balance_usd: Option<StringEncodedDecimal>,
    label: Option<String>,
    pct: Option<StringEncodedDecimal>,
}

impl HolderItemBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn balance(mut self, value: StringEncodedDecimal) -> Self {
        self.balance = Some(value);
        self
    }

    pub fn balance_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.balance_usd = Some(value);
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn pct(mut self, value: StringEncodedDecimal) -> Self {
        self.pct = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`HolderItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](HolderItemBuilder::address)
    /// - [`balance`](HolderItemBuilder::balance)
    /// - [`balance_usd`](HolderItemBuilder::balance_usd)
    /// - [`pct`](HolderItemBuilder::pct)
    pub fn build(self) -> Result<HolderItem, BuildError> {
        Ok(HolderItem {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            balance: self
                .balance
                .ok_or_else(|| BuildError::missing_field("balance"))?,
            balance_usd: self
                .balance_usd
                .ok_or_else(|| BuildError::missing_field("balance_usd"))?,
            label: self.label,
            pct: self.pct.ok_or_else(|| BuildError::missing_field("pct"))?,
        })
    }
}
