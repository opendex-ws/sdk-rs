pub use crate::prelude::*;

/// One charity destination in a donation share.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenMarketPumpfunFeeShareCharity {
    /// Charity wallet address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Charity display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl TokenMarketPumpfunFeeShareCharity {
    pub fn builder() -> TokenMarketPumpfunFeeShareCharityBuilder {
        <TokenMarketPumpfunFeeShareCharityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketPumpfunFeeShareCharityBuilder {
    address: Option<String>,
    name: Option<String>,
}

impl TokenMarketPumpfunFeeShareCharityBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketPumpfunFeeShareCharity`].
    pub fn build(self) -> Result<TokenMarketPumpfunFeeShareCharity, BuildError> {
        Ok(TokenMarketPumpfunFeeShareCharity {
            address: self.address,
            name: self.name,
        })
    }
}
