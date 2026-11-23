pub use crate::prelude::*;

/// Bot attribution for one custom integration caller.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalTradeAutomationBot {
    pub id: String,
    #[serde(rename = "isEnabled")]
    pub is_enabled: bool,
    pub source: CustomSignalCallSource,
}

impl CustomSignalTradeAutomationBot {
    pub fn builder() -> CustomSignalTradeAutomationBotBuilder {
        <CustomSignalTradeAutomationBotBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalTradeAutomationBotBuilder {
    id: Option<String>,
    is_enabled: Option<bool>,
    source: Option<CustomSignalCallSource>,
}

impl CustomSignalTradeAutomationBotBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn is_enabled(mut self, value: bool) -> Self {
        self.is_enabled = Some(value);
        self
    }

    pub fn source(mut self, value: CustomSignalCallSource) -> Self {
        self.source = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalTradeAutomationBot`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](CustomSignalTradeAutomationBotBuilder::id)
    /// - [`is_enabled`](CustomSignalTradeAutomationBotBuilder::is_enabled)
    /// - [`source`](CustomSignalTradeAutomationBotBuilder::source)
    pub fn build(self) -> Result<CustomSignalTradeAutomationBot, BuildError> {
        Ok(CustomSignalTradeAutomationBot {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            is_enabled: self
                .is_enabled
                .ok_or_else(|| BuildError::missing_field("is_enabled"))?,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
        })
    }
}
