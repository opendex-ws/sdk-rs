pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistSourceIdentityFour {
    #[serde(flatten)]
    pub wallet_source_identity_fields: WalletSourceIdentity,
    /// Identifies this object as a wallet source; always `WALLET`.
    pub r#type: WatchlistSourceIdentityFourType,
}

impl WatchlistSourceIdentityFour {
    pub fn builder() -> WatchlistSourceIdentityFourBuilder {
        <WatchlistSourceIdentityFourBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourceIdentityFourBuilder {
    wallet_source_identity_fields: Option<WalletSourceIdentity>,
    r#type: Option<WatchlistSourceIdentityFourType>,
}

impl WatchlistSourceIdentityFourBuilder {
    pub fn wallet_source_identity_fields(mut self, value: WalletSourceIdentity) -> Self {
        self.wallet_source_identity_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: WatchlistSourceIdentityFourType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourceIdentityFour`].
    /// This method will fail if any of the following fields are not set:
    /// - [`wallet_source_identity_fields`](WatchlistSourceIdentityFourBuilder::wallet_source_identity_fields)
    /// - [`r#type`](WatchlistSourceIdentityFourBuilder::r#type)
    pub fn build(self) -> Result<WatchlistSourceIdentityFour, BuildError> {
        Ok(WatchlistSourceIdentityFour {
            wallet_source_identity_fields: self
                .wallet_source_identity_fields
                .ok_or_else(|| BuildError::missing_field("wallet_source_identity_fields"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
