pub use crate::prelude::*;

/// Represents a bot balance change and the time it was recorded.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BotBalanceChange {
    /// Balance change amount in US dollars.
    #[serde(rename = "amountUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub amount_usd: f64,
    /// When the balance changed.
    pub timestamp: ReadableTimestamp,
}

impl BotBalanceChange {
    pub fn builder() -> BotBalanceChangeBuilder {
        <BotBalanceChangeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotBalanceChangeBuilder {
    amount_usd: Option<f64>,
    timestamp: Option<ReadableTimestamp>,
}

impl BotBalanceChangeBuilder {
    pub fn amount_usd(mut self, value: f64) -> Self {
        self.amount_usd = Some(value);
        self
    }

    pub fn timestamp(mut self, value: ReadableTimestamp) -> Self {
        self.timestamp = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotBalanceChange`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount_usd`](BotBalanceChangeBuilder::amount_usd)
    /// - [`timestamp`](BotBalanceChangeBuilder::timestamp)
    pub fn build(self) -> Result<BotBalanceChange, BuildError> {
        Ok(BotBalanceChange {
            amount_usd: self
                .amount_usd
                .ok_or_else(|| BuildError::missing_field("amount_usd"))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
        })
    }
}
