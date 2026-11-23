pub use crate::prelude::*;

/// Identifies an automation bot associated with a trade by its UUID and source identity.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeAutomationBot {
    #[serde(flatten)]
    pub trade_automation_bot_base_fields: TradeAutomationBotBase,
    /// Resolved identity of the source followed by this bot. The type discriminator identifies the source family and its fields.
    pub source: WatchlistSourceIdentity,
}

impl TradeAutomationBot {
    pub fn builder() -> TradeAutomationBotBuilder {
        <TradeAutomationBotBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeAutomationBotBuilder {
    trade_automation_bot_base_fields: Option<TradeAutomationBotBase>,
    source: Option<WatchlistSourceIdentity>,
}

impl TradeAutomationBotBuilder {
    pub fn trade_automation_bot_base_fields(mut self, value: TradeAutomationBotBase) -> Self {
        self.trade_automation_bot_base_fields = Some(value);
        self
    }

    pub fn source(mut self, value: WatchlistSourceIdentity) -> Self {
        self.source = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeAutomationBot`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_automation_bot_base_fields`](TradeAutomationBotBuilder::trade_automation_bot_base_fields)
    /// - [`source`](TradeAutomationBotBuilder::source)
    pub fn build(self) -> Result<TradeAutomationBot, BuildError> {
        Ok(TradeAutomationBot {
            trade_automation_bot_base_fields: self
                .trade_automation_bot_base_fields
                .ok_or_else(|| BuildError::missing_field("trade_automation_bot_base_fields"))?,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
        })
    }
}
