pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AddFavouriteRequest {
    /// Chain the token is on.
    pub chain: Chain,
    /// Address of the token to favourite.
    #[serde(rename = "tokenAddress")]
    pub token_address: Address,
}

impl AddFavouriteRequest {
    pub fn builder() -> AddFavouriteRequestBuilder {
        <AddFavouriteRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddFavouriteRequestBuilder {
    chain: Option<Chain>,
    token_address: Option<Address>,
}

impl AddFavouriteRequestBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn token_address(mut self, value: Address) -> Self {
        self.token_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AddFavouriteRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](AddFavouriteRequestBuilder::chain)
    /// - [`token_address`](AddFavouriteRequestBuilder::token_address)
    pub fn build(self) -> Result<AddFavouriteRequest, BuildError> {
        Ok(AddFavouriteRequest {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
        })
    }
}
