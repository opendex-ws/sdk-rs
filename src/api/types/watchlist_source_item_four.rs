pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistSourceItemFour {
    #[serde(flatten)]
    pub wallet_source_identity_fields: WalletSourceIdentity,
    /// Identifies this watchlist source as a wallet source. The value is always `WALLET`.
    pub r#type: WatchlistSourceItemFourType,
    pub automation: TradeAutomation,
}

impl WatchlistSourceItemFour {
    pub fn builder() -> WatchlistSourceItemFourBuilder {
        <WatchlistSourceItemFourBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourceItemFourBuilder {
    wallet_source_identity_fields: Option<WalletSourceIdentity>,
    r#type: Option<WatchlistSourceItemFourType>,
    automation: Option<TradeAutomation>,
}

impl WatchlistSourceItemFourBuilder {
    pub fn wallet_source_identity_fields(mut self, value: WalletSourceIdentity) -> Self {
        self.wallet_source_identity_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: WatchlistSourceItemFourType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn automation(mut self, value: TradeAutomation) -> Self {
        self.automation = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourceItemFour`].
    /// This method will fail if any of the following fields are not set:
    /// - [`wallet_source_identity_fields`](WatchlistSourceItemFourBuilder::wallet_source_identity_fields)
    /// - [`r#type`](WatchlistSourceItemFourBuilder::r#type)
    /// - [`automation`](WatchlistSourceItemFourBuilder::automation)
    pub fn build(self) -> Result<WatchlistSourceItemFour, BuildError> {
        Ok(WatchlistSourceItemFour {
            wallet_source_identity_fields: self
                .wallet_source_identity_fields
                .ok_or_else(|| BuildError::missing_field("wallet_source_identity_fields"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            automation: self
                .automation
                .ok_or_else(|| BuildError::missing_field("automation"))?,
        })
    }
}
