pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BotBalanceChange {
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub amount: f64,
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub timestamp: DateTime<FixedOffset>,
}

impl BotBalanceChange {
    pub fn builder() -> BotBalanceChangeBuilder {
        <BotBalanceChangeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotBalanceChangeBuilder {
    amount: Option<f64>,
    timestamp: Option<DateTime<FixedOffset>>,
}

impl BotBalanceChangeBuilder {
    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn timestamp(mut self, value: DateTime<FixedOffset>) -> Self {
        self.timestamp = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotBalanceChange`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](BotBalanceChangeBuilder::amount)
    /// - [`timestamp`](BotBalanceChangeBuilder::timestamp)
    pub fn build(self) -> Result<BotBalanceChange, BuildError> {
        Ok(BotBalanceChange {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
        })
    }
}
