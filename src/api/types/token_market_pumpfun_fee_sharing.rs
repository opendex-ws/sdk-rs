pub use crate::prelude::*;

/// Pump.fun creator-fee sharing config scraped from the sharing-config PDA.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenMarketPumpfunFeeSharing {
    /// Sharing-config PDA address.
    pub address: String,
    /// Admin pubkey that can update the sharing config.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admin: Option<String>,
    /// Whether the admin key has been revoked.
    #[serde(rename = "adminRevoked")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admin_revoked: Option<bool>,
    /// Token mint the sharing config belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mint: Option<String>,
    /// Every destination the creator fees are split across. Always serialized,
    /// empty when the config has no shareholders.
    pub shareholders: Vec<TokenMarketPumpfunFeeShareholder>,
}

impl TokenMarketPumpfunFeeSharing {
    pub fn builder() -> TokenMarketPumpfunFeeSharingBuilder {
        <TokenMarketPumpfunFeeSharingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketPumpfunFeeSharingBuilder {
    address: Option<String>,
    admin: Option<String>,
    admin_revoked: Option<bool>,
    mint: Option<String>,
    shareholders: Option<Vec<TokenMarketPumpfunFeeShareholder>>,
}

impl TokenMarketPumpfunFeeSharingBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn admin(mut self, value: impl Into<String>) -> Self {
        self.admin = Some(value.into());
        self
    }

    pub fn admin_revoked(mut self, value: bool) -> Self {
        self.admin_revoked = Some(value);
        self
    }

    pub fn mint(mut self, value: impl Into<String>) -> Self {
        self.mint = Some(value.into());
        self
    }

    pub fn shareholders(mut self, value: Vec<TokenMarketPumpfunFeeShareholder>) -> Self {
        self.shareholders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketPumpfunFeeSharing`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](TokenMarketPumpfunFeeSharingBuilder::address)
    /// - [`shareholders`](TokenMarketPumpfunFeeSharingBuilder::shareholders)
    pub fn build(self) -> Result<TokenMarketPumpfunFeeSharing, BuildError> {
        Ok(TokenMarketPumpfunFeeSharing {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            admin: self.admin,
            admin_revoked: self.admin_revoked,
            mint: self.mint,
            shareholders: self
                .shareholders
                .ok_or_else(|| BuildError::missing_field("shareholders"))?,
        })
    }
}
