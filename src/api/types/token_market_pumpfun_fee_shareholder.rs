pub use crate::prelude::*;

/// One creator-fee destination and its share.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenMarketPumpfunFeeShareholder {
    /// Destination wallet for this share.
    pub address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub donation: Option<TokenMarketPumpfunFeeShareDonation>,
    /// Destination kind when known. One of wallet, social, or donation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Share of creator fees in basis points. 10000 is 100%.
    #[serde(rename = "shareBps")]
    pub share_bps: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub social: Option<TokenMarketPumpfunFeeShareSocial>,
}

impl TokenMarketPumpfunFeeShareholder {
    pub fn builder() -> TokenMarketPumpfunFeeShareholderBuilder {
        <TokenMarketPumpfunFeeShareholderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketPumpfunFeeShareholderBuilder {
    address: Option<String>,
    donation: Option<TokenMarketPumpfunFeeShareDonation>,
    kind: Option<String>,
    share_bps: Option<i64>,
    social: Option<TokenMarketPumpfunFeeShareSocial>,
}

impl TokenMarketPumpfunFeeShareholderBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn donation(mut self, value: TokenMarketPumpfunFeeShareDonation) -> Self {
        self.donation = Some(value);
        self
    }

    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = Some(value.into());
        self
    }

    pub fn share_bps(mut self, value: i64) -> Self {
        self.share_bps = Some(value);
        self
    }

    pub fn social(mut self, value: TokenMarketPumpfunFeeShareSocial) -> Self {
        self.social = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketPumpfunFeeShareholder`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](TokenMarketPumpfunFeeShareholderBuilder::address)
    /// - [`share_bps`](TokenMarketPumpfunFeeShareholderBuilder::share_bps)
    pub fn build(self) -> Result<TokenMarketPumpfunFeeShareholder, BuildError> {
        Ok(TokenMarketPumpfunFeeShareholder {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            donation: self.donation,
            kind: self.kind,
            share_bps: self
                .share_bps
                .ok_or_else(|| BuildError::missing_field("share_bps"))?,
            social: self.social,
        })
    }
}
