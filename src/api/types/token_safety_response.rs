pub use crate::prelude::*;

/// Response containing a token’s safety, market-risk, and holder-distribution information.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenSafetyResponse {
    /// Safety and trading-risk indicators for the token.
    pub audit: TokenMarketAudit,
    /// Holder counts and the share of supply each group holds.
    pub holders: TokenMarketHolderInfo,
}

impl TokenSafetyResponse {
    pub fn builder() -> TokenSafetyResponseBuilder {
        <TokenSafetyResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSafetyResponseBuilder {
    audit: Option<TokenMarketAudit>,
    holders: Option<TokenMarketHolderInfo>,
}

impl TokenSafetyResponseBuilder {
    pub fn audit(mut self, value: TokenMarketAudit) -> Self {
        self.audit = Some(value);
        self
    }

    pub fn holders(mut self, value: TokenMarketHolderInfo) -> Self {
        self.holders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenSafetyResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`audit`](TokenSafetyResponseBuilder::audit)
    /// - [`holders`](TokenSafetyResponseBuilder::holders)
    pub fn build(self) -> Result<TokenSafetyResponse, BuildError> {
        Ok(TokenSafetyResponse {
            audit: self
                .audit
                .ok_or_else(|| BuildError::missing_field("audit"))?,
            holders: self
                .holders
                .ok_or_else(|| BuildError::missing_field("holders"))?,
        })
    }
}
