pub use crate::prelude::*;

/// Shared fields of TradeAutomation, independent of the source type.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradeAutomationBase {
    /// Whether `bots` has any entries.
    #[serde(rename = "hasBot")]
    pub has_bot: bool,
}

impl TradeAutomationBase {
    pub fn builder() -> TradeAutomationBaseBuilder {
        <TradeAutomationBaseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeAutomationBaseBuilder {
    has_bot: Option<bool>,
}

impl TradeAutomationBaseBuilder {
    pub fn has_bot(mut self, value: bool) -> Self {
        self.has_bot = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeAutomationBase`].
    /// This method will fail if any of the following fields are not set:
    /// - [`has_bot`](TradeAutomationBaseBuilder::has_bot)
    pub fn build(self) -> Result<TradeAutomationBase, BuildError> {
        Ok(TradeAutomationBase {
            has_bot: self
                .has_bot
                .ok_or_else(|| BuildError::missing_field("has_bot"))?,
        })
    }
}
