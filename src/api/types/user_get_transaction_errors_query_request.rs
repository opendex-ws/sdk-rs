pub use crate::prelude::*;

/// Query parameters for user_get_transaction_errors
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserGetTransactionErrorsQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(rename = "botId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot_id: Option<String>,
    #[serde(rename = "botType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot_type: Option<BotType>,
}

impl UserGetTransactionErrorsQueryRequest {
    pub fn builder() -> UserGetTransactionErrorsQueryRequestBuilder {
        <UserGetTransactionErrorsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserGetTransactionErrorsQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
    bot_id: Option<String>,
    bot_type: Option<BotType>,
}

impl UserGetTransactionErrorsQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn bot_id(mut self, value: impl Into<String>) -> Self {
        self.bot_id = Some(value.into());
        self
    }

    pub fn bot_type(mut self, value: BotType) -> Self {
        self.bot_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserGetTransactionErrorsQueryRequest`].
    pub fn build(self) -> Result<UserGetTransactionErrorsQueryRequest, BuildError> {
        Ok(UserGetTransactionErrorsQueryRequest {
            page: self.page,
            limit: self.limit,
            bot_id: self.bot_id,
            bot_type: self.bot_type,
        })
    }
}
