pub use crate::prelude::*;

/// Shared fields of TradeAutomationBot, independent of the source type.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradeAutomationBotBase {
    /// UUID of the autobuy or copy-trade bot.
    pub id: String,
    #[serde(rename = "isEnabled")]
    pub is_enabled: bool,
}

impl TradeAutomationBotBase {
    pub fn builder() -> TradeAutomationBotBaseBuilder {
        <TradeAutomationBotBaseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeAutomationBotBaseBuilder {
    id: Option<String>,
    is_enabled: Option<bool>,
}

impl TradeAutomationBotBaseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn is_enabled(mut self, value: bool) -> Self {
        self.is_enabled = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeAutomationBotBase`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](TradeAutomationBotBaseBuilder::id)
    /// - [`is_enabled`](TradeAutomationBotBaseBuilder::is_enabled)
    pub fn build(self) -> Result<TradeAutomationBotBase, BuildError> {
        Ok(TradeAutomationBotBase {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            is_enabled: self
                .is_enabled
                .ok_or_else(|| BuildError::missing_field("is_enabled"))?,
        })
    }
}
