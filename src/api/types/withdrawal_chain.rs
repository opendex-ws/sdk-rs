pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WithdrawalChain {
    pub currencies: Vec<WithdrawalCurrency>,
    pub id: i64,
    pub name: String,
    #[serde(rename = "vmType")]
    pub vm_type: String,
}

impl WithdrawalChain {
    pub fn builder() -> WithdrawalChainBuilder {
        <WithdrawalChainBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WithdrawalChainBuilder {
    currencies: Option<Vec<WithdrawalCurrency>>,
    id: Option<i64>,
    name: Option<String>,
    vm_type: Option<String>,
}

impl WithdrawalChainBuilder {
    pub fn currencies(mut self, value: Vec<WithdrawalCurrency>) -> Self {
        self.currencies = Some(value);
        self
    }

    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn vm_type(mut self, value: impl Into<String>) -> Self {
        self.vm_type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WithdrawalChain`].
    /// This method will fail if any of the following fields are not set:
    /// - [`currencies`](WithdrawalChainBuilder::currencies)
    /// - [`id`](WithdrawalChainBuilder::id)
    /// - [`name`](WithdrawalChainBuilder::name)
    /// - [`vm_type`](WithdrawalChainBuilder::vm_type)
    pub fn build(self) -> Result<WithdrawalChain, BuildError> {
        Ok(WithdrawalChain {
            currencies: self
                .currencies
                .ok_or_else(|| BuildError::missing_field("currencies"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            vm_type: self
                .vm_type
                .ok_or_else(|| BuildError::missing_field("vm_type"))?,
        })
    }
}
