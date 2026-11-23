pub use crate::prelude::*;

/// Donation config for a charity fee-share destination.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenMarketPumpfunFeeShareDonation {
    /// Charity destinations in this donation share.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charities: Option<Vec<TokenMarketPumpfunFeeShareCharity>>,
    /// Donation config id.
    #[serde(rename = "configId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_id: Option<String>,
}

impl TokenMarketPumpfunFeeShareDonation {
    pub fn builder() -> TokenMarketPumpfunFeeShareDonationBuilder {
        <TokenMarketPumpfunFeeShareDonationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketPumpfunFeeShareDonationBuilder {
    charities: Option<Vec<TokenMarketPumpfunFeeShareCharity>>,
    config_id: Option<String>,
}

impl TokenMarketPumpfunFeeShareDonationBuilder {
    pub fn charities(mut self, value: Vec<TokenMarketPumpfunFeeShareCharity>) -> Self {
        self.charities = Some(value);
        self
    }

    pub fn config_id(mut self, value: impl Into<String>) -> Self {
        self.config_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketPumpfunFeeShareDonation`].
    pub fn build(self) -> Result<TokenMarketPumpfunFeeShareDonation, BuildError> {
        Ok(TokenMarketPumpfunFeeShareDonation {
            charities: self.charities,
            config_id: self.config_id,
        })
    }
}
