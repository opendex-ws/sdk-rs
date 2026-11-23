pub use crate::prelude::*;

/// Bots visible to the requesting user for this caller. Anonymous requests have `hasBot` `false` and an empty bots array.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CustomSignalTradeAutomation {
    /// Bots for this caller or its entire integration, within the requesting user's organization.
    pub bots: Vec<CustomSignalTradeAutomationBot>,
    #[serde(rename = "hasBot")]
    pub has_bot: bool,
}

impl CustomSignalTradeAutomation {
    pub fn builder() -> CustomSignalTradeAutomationBuilder {
        <CustomSignalTradeAutomationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalTradeAutomationBuilder {
    bots: Option<Vec<CustomSignalTradeAutomationBot>>,
    has_bot: Option<bool>,
}

impl CustomSignalTradeAutomationBuilder {
    pub fn bots(mut self, value: Vec<CustomSignalTradeAutomationBot>) -> Self {
        self.bots = Some(value);
        self
    }

    pub fn has_bot(mut self, value: bool) -> Self {
        self.has_bot = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalTradeAutomation`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bots`](CustomSignalTradeAutomationBuilder::bots)
    /// - [`has_bot`](CustomSignalTradeAutomationBuilder::has_bot)
    pub fn build(self) -> Result<CustomSignalTradeAutomation, BuildError> {
        Ok(CustomSignalTradeAutomation {
            bots: self.bots.ok_or_else(|| BuildError::missing_field("bots"))?,
            has_bot: self
                .has_bot
                .ok_or_else(|| BuildError::missing_field("has_bot"))?,
        })
    }
}
