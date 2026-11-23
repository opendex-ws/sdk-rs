pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BotSourceIdentityFour {
    #[serde(flatten)]
    pub wallet_source_identity_fields: WalletSourceIdentity,
    pub r#type: BotSourceIdentityFourType,
}

impl BotSourceIdentityFour {
    pub fn builder() -> BotSourceIdentityFourBuilder {
        <BotSourceIdentityFourBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotSourceIdentityFourBuilder {
    wallet_source_identity_fields: Option<WalletSourceIdentity>,
    r#type: Option<BotSourceIdentityFourType>,
}

impl BotSourceIdentityFourBuilder {
    pub fn wallet_source_identity_fields(mut self, value: WalletSourceIdentity) -> Self {
        self.wallet_source_identity_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: BotSourceIdentityFourType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotSourceIdentityFour`].
    /// This method will fail if any of the following fields are not set:
    /// - [`wallet_source_identity_fields`](BotSourceIdentityFourBuilder::wallet_source_identity_fields)
    /// - [`r#type`](BotSourceIdentityFourBuilder::r#type)
    pub fn build(self) -> Result<BotSourceIdentityFour, BuildError> {
        Ok(BotSourceIdentityFour {
            wallet_source_identity_fields: self
                .wallet_source_identity_fields
                .ok_or_else(|| BuildError::missing_field("wallet_source_identity_fields"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
