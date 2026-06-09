pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SetEnabledRequest {
    #[serde(default)]
    pub enabled: bool,
}

impl SetEnabledRequest {
    pub fn builder() -> SetEnabledRequestBuilder {
        <SetEnabledRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetEnabledRequestBuilder {
    enabled: Option<bool>,
}

impl SetEnabledRequestBuilder {
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SetEnabledRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`enabled`](SetEnabledRequestBuilder::enabled)
    pub fn build(self) -> Result<SetEnabledRequest, BuildError> {
        Ok(SetEnabledRequest {
            enabled: self
                .enabled
                .ok_or_else(|| BuildError::missing_field("enabled"))?,
        })
    }
}
