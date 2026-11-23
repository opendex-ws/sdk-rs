pub use crate::prelude::*;

/// A human label attached to a wallet address. Many wallets can share a label;
/// a wallet can carry multiple labels from different sources.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WalletLabelInfo {
    /// Platform username, when the source stores one apart from the display label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handle: Option<String>,
    /// The label itself, such as an exchange or a known trader name.
    /// For FOMO this is the display name; for Pump.fun it is the public handle.
    pub label: String,
    /// Avatar to show alongside the label.
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
    /// Who supplied the label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<WalletLabelInfoSource>,
}

impl WalletLabelInfo {
    pub fn builder() -> WalletLabelInfoBuilder {
        <WalletLabelInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletLabelInfoBuilder {
    handle: Option<String>,
    label: Option<String>,
    photo_id: Option<String>,
    source: Option<WalletLabelInfoSource>,
}

impl WalletLabelInfoBuilder {
    pub fn handle(mut self, value: impl Into<String>) -> Self {
        self.handle = Some(value.into());
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn photo_id(mut self, value: impl Into<String>) -> Self {
        self.photo_id = Some(value.into());
        self
    }

    pub fn source(mut self, value: WalletLabelInfoSource) -> Self {
        self.source = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletLabelInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`label`](WalletLabelInfoBuilder::label)
    pub fn build(self) -> Result<WalletLabelInfo, BuildError> {
        Ok(WalletLabelInfo {
            handle: self.handle,
            label: self
                .label
                .ok_or_else(|| BuildError::missing_field("label"))?,
            photo_id: self.photo_id,
            source: self.source,
        })
    }
}
