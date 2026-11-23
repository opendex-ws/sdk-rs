pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CustomSignalIntegrationsResponse {
    pub enabled: bool,
    pub integrations: Vec<CustomSignalIntegrationDescriptor>,
}

impl CustomSignalIntegrationsResponse {
    pub fn builder() -> CustomSignalIntegrationsResponseBuilder {
        <CustomSignalIntegrationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalIntegrationsResponseBuilder {
    enabled: Option<bool>,
    integrations: Option<Vec<CustomSignalIntegrationDescriptor>>,
}

impl CustomSignalIntegrationsResponseBuilder {
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn integrations(mut self, value: Vec<CustomSignalIntegrationDescriptor>) -> Self {
        self.integrations = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalIntegrationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`enabled`](CustomSignalIntegrationsResponseBuilder::enabled)
    /// - [`integrations`](CustomSignalIntegrationsResponseBuilder::integrations)
    pub fn build(self) -> Result<CustomSignalIntegrationsResponse, BuildError> {
        Ok(CustomSignalIntegrationsResponse {
            enabled: self
                .enabled
                .ok_or_else(|| BuildError::missing_field("enabled"))?,
            integrations: self
                .integrations
                .ok_or_else(|| BuildError::missing_field("integrations"))?,
        })
    }
}
