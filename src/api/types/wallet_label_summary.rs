pub use crate::prelude::*;

/// One distinct label, with how many wallets carry it.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WalletLabelSummary {
    pub label: String,
    /// Avatar for the label, taken from the first wallet carrying it.
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
    /// Which platform supplied it, when it normalizes to a known one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<WalletLabelSummarySource>,
    /// How many wallets carry this label on the requested chain.
    #[serde(rename = "walletCount")]
    pub wallet_count: i64,
}

impl WalletLabelSummary {
    pub fn builder() -> WalletLabelSummaryBuilder {
        <WalletLabelSummaryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletLabelSummaryBuilder {
    label: Option<String>,
    photo_id: Option<String>,
    source: Option<WalletLabelSummarySource>,
    wallet_count: Option<i64>,
}

impl WalletLabelSummaryBuilder {
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn photo_id(mut self, value: impl Into<String>) -> Self {
        self.photo_id = Some(value.into());
        self
    }

    pub fn source(mut self, value: WalletLabelSummarySource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn wallet_count(mut self, value: i64) -> Self {
        self.wallet_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletLabelSummary`].
    /// This method will fail if any of the following fields are not set:
    /// - [`label`](WalletLabelSummaryBuilder::label)
    /// - [`wallet_count`](WalletLabelSummaryBuilder::wallet_count)
    pub fn build(self) -> Result<WalletLabelSummary, BuildError> {
        Ok(WalletLabelSummary {
            label: self
                .label
                .ok_or_else(|| BuildError::missing_field("label"))?,
            photo_id: self.photo_id,
            source: self.source,
            wallet_count: self
                .wallet_count
                .ok_or_else(|| BuildError::missing_field("wallet_count"))?,
        })
    }
}
