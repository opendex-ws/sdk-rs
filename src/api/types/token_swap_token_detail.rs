pub use crate::prelude::*;

/// Token identity details, including the total token supply as a numeric value rounded to 8 decimal places and as an exact decimal string.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenSwapTokenDetail {
    #[serde(flatten)]
    pub token_identity_fields: TokenIdentity,
    /// Total supply of the token.
    #[serde(rename = "tokenSupply")]
    #[serde(with = "crate::core::number_serializers")]
    pub token_supply: f64,
    /// Exact decimal string for `tokenSupply`.
    #[serde(rename = "tokenSupplyStr")]
    pub token_supply_str: String,
}

impl TokenSwapTokenDetail {
    pub fn builder() -> TokenSwapTokenDetailBuilder {
        <TokenSwapTokenDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSwapTokenDetailBuilder {
    token_identity_fields: Option<TokenIdentity>,
    token_supply: Option<f64>,
    token_supply_str: Option<String>,
}

impl TokenSwapTokenDetailBuilder {
    pub fn token_identity_fields(mut self, value: TokenIdentity) -> Self {
        self.token_identity_fields = Some(value);
        self
    }

    pub fn token_supply(mut self, value: f64) -> Self {
        self.token_supply = Some(value);
        self
    }

    pub fn token_supply_str(mut self, value: impl Into<String>) -> Self {
        self.token_supply_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenSwapTokenDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_identity_fields`](TokenSwapTokenDetailBuilder::token_identity_fields)
    /// - [`token_supply`](TokenSwapTokenDetailBuilder::token_supply)
    /// - [`token_supply_str`](TokenSwapTokenDetailBuilder::token_supply_str)
    pub fn build(self) -> Result<TokenSwapTokenDetail, BuildError> {
        Ok(TokenSwapTokenDetail {
            token_identity_fields: self
                .token_identity_fields
                .ok_or_else(|| BuildError::missing_field("token_identity_fields"))?,
            token_supply: self
                .token_supply
                .ok_or_else(|| BuildError::missing_field("token_supply"))?,
            token_supply_str: self
                .token_supply_str
                .ok_or_else(|| BuildError::missing_field("token_supply_str"))?,
        })
    }
}
