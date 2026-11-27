pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UserWalletSellRequest {
    /// Share of the wallet's token balance to sell, from 0 to 100.
    #[serde(with = "crate::core::number_serializers")]
    pub pct: f64,
}

impl UserWalletSellRequest {
    pub fn builder() -> UserWalletSellRequestBuilder {
        <UserWalletSellRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserWalletSellRequestBuilder {
    pct: Option<f64>,
}

impl UserWalletSellRequestBuilder {
    pub fn pct(mut self, value: f64) -> Self {
        self.pct = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserWalletSellRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pct`](UserWalletSellRequestBuilder::pct)
    pub fn build(self) -> Result<UserWalletSellRequest, BuildError> {
        Ok(UserWalletSellRequest {
            pct: self.pct.ok_or_else(|| BuildError::missing_field("pct"))?,
        })
    }
}

