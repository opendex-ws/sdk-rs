pub use crate::prelude::*;

/// Reports resolved bot attribution associated with a trade. `bots` lists the available attribution records, and `hasBot` is `true` exactly when the list is non-empty.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradeAutomation {
    #[serde(flatten)]
    pub trade_automation_base_fields: TradeAutomationBase,
    /// Bots that opened this trade. Bots whose source no longer resolves are left out.
    pub bots: Vec<TradeAutomationBot>,
}

impl TradeAutomation {
    pub fn builder() -> TradeAutomationBuilder {
        <TradeAutomationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeAutomationBuilder {
    trade_automation_base_fields: Option<TradeAutomationBase>,
    bots: Option<Vec<TradeAutomationBot>>,
}

impl TradeAutomationBuilder {
    pub fn trade_automation_base_fields(mut self, value: TradeAutomationBase) -> Self {
        self.trade_automation_base_fields = Some(value);
        self
    }

    pub fn bots(mut self, value: Vec<TradeAutomationBot>) -> Self {
        self.bots = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeAutomation`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_automation_base_fields`](TradeAutomationBuilder::trade_automation_base_fields)
    /// - [`bots`](TradeAutomationBuilder::bots)
    pub fn build(self) -> Result<TradeAutomation, BuildError> {
        Ok(TradeAutomation {
            trade_automation_base_fields: self
                .trade_automation_base_fields
                .ok_or_else(|| BuildError::missing_field("trade_automation_base_fields"))?,
            bots: self.bots.ok_or_else(|| BuildError::missing_field("bots"))?,
        })
    }
}
