pub use crate::prelude::*;

/// Duplicate marketplace subscription error. `botId` is nullable and contains an ID only when the existing bot is visible in the authenticated user's organization.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MarketplaceConflict {
    /// Existing bot identity when it is visible to the authenticated user and organization.
    #[serde(rename = "botId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<MarketplaceConflictCode>,
    /// Optional specific error code, such as `venue_wallets_preparing`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Human-readable explanation of the error. Match on `error` instead.
    pub message: String,
    /// When `true`, retry after the response's Retry-After delay.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retryable: Option<bool>,
}

impl MarketplaceConflict {
    pub fn builder() -> MarketplaceConflictBuilder {
        <MarketplaceConflictBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketplaceConflictBuilder {
    bot_id: Option<String>,
    error: Option<MarketplaceConflictCode>,
    code: Option<String>,
    message: Option<String>,
    retryable: Option<bool>,
}

impl MarketplaceConflictBuilder {
    pub fn bot_id(mut self, value: impl Into<String>) -> Self {
        self.bot_id = Some(value.into());
        self
    }

    pub fn error(mut self, value: MarketplaceConflictCode) -> Self {
        self.error = Some(value);
        self
    }

    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn retryable(mut self, value: bool) -> Self {
        self.retryable = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketplaceConflict`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message`](MarketplaceConflictBuilder::message)
    pub fn build(self) -> Result<MarketplaceConflict, BuildError> {
        Ok(MarketplaceConflict {
            bot_id: self.bot_id,
            error: self.error,
            code: self.code,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
            retryable: self.retryable,
        })
    }
}
