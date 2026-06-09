pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CommissionItem {
    pub chain: SupportedChainName,
    #[serde(rename = "feeType")]
    #[serde(default)]
    pub fee_type: String,
    #[serde(rename = "fromUser")]
    #[serde(default)]
    pub from_user: String,
    #[serde(rename = "revenueUsd")]
    #[serde(default)]
    pub revenue_usd: StringEncodedDecimal,
    #[serde(default)]
    pub timestamp: i64,
}

impl CommissionItem {
    pub fn builder() -> CommissionItemBuilder {
        <CommissionItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CommissionItemBuilder {
    chain: Option<SupportedChainName>,
    fee_type: Option<String>,
    from_user: Option<String>,
    revenue_usd: Option<StringEncodedDecimal>,
    timestamp: Option<i64>,
}

impl CommissionItemBuilder {
    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn fee_type(mut self, value: impl Into<String>) -> Self {
        self.fee_type = Some(value.into());
        self
    }

    pub fn from_user(mut self, value: impl Into<String>) -> Self {
        self.from_user = Some(value.into());
        self
    }

    pub fn revenue_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.revenue_usd = Some(value);
        self
    }

    pub fn timestamp(mut self, value: i64) -> Self {
        self.timestamp = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CommissionItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](CommissionItemBuilder::chain)
    /// - [`fee_type`](CommissionItemBuilder::fee_type)
    /// - [`from_user`](CommissionItemBuilder::from_user)
    /// - [`revenue_usd`](CommissionItemBuilder::revenue_usd)
    /// - [`timestamp`](CommissionItemBuilder::timestamp)
    pub fn build(self) -> Result<CommissionItem, BuildError> {
        Ok(CommissionItem {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            fee_type: self
                .fee_type
                .ok_or_else(|| BuildError::missing_field("fee_type"))?,
            from_user: self
                .from_user
                .ok_or_else(|| BuildError::missing_field("from_user"))?,
            revenue_usd: self
                .revenue_usd
                .ok_or_else(|| BuildError::missing_field("revenue_usd"))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
        })
    }
}
