pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotStatsItem {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub trades: i64,
    #[serde(rename = "unrealizedValueUsd")]
    #[serde(default)]
    pub unrealized_value_usd: StringEncodedDecimal,
}

impl BotStatsItem {
    pub fn builder() -> BotStatsItemBuilder {
        <BotStatsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotStatsItemBuilder {
    id: Option<String>,
    name: Option<String>,
    trades: Option<i64>,
    unrealized_value_usd: Option<StringEncodedDecimal>,
}

impl BotStatsItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn trades(mut self, value: i64) -> Self {
        self.trades = Some(value);
        self
    }

    pub fn unrealized_value_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.unrealized_value_usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotStatsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](BotStatsItemBuilder::id)
    /// - [`name`](BotStatsItemBuilder::name)
    /// - [`trades`](BotStatsItemBuilder::trades)
    /// - [`unrealized_value_usd`](BotStatsItemBuilder::unrealized_value_usd)
    pub fn build(self) -> Result<BotStatsItem, BuildError> {
        Ok(BotStatsItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
            unrealized_value_usd: self
                .unrealized_value_usd
                .ok_or_else(|| BuildError::missing_field("unrealized_value_usd"))?,
        })
    }
}
