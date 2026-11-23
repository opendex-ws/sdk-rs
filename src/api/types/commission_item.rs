pub use crate::prelude::*;

/// A referral commission record containing the referred user, chain, fee type, recording time, and commission revenue in USD.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CommissionItem {
    /// Chain the commission was generated on.
    pub chain: Chain,
    /// Fee category behind the commission. Currently always `AffiliateTrade`.
    #[serde(rename = "feeType")]
    pub fee_type: String,
    /// Username of the referred user who generated the fee, or their user ID when unset.
    #[serde(rename = "fromUser")]
    pub from_user: String,
    /// Commission earned, in USD.
    #[serde(rename = "revenueUsd")]
    pub revenue_usd: DecimalNumber,
    /// Unix seconds when the commission was recorded.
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
    chain: Option<Chain>,
    fee_type: Option<String>,
    from_user: Option<String>,
    revenue_usd: Option<DecimalNumber>,
    timestamp: Option<i64>,
}

impl CommissionItemBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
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

    pub fn revenue_usd(mut self, value: DecimalNumber) -> Self {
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
