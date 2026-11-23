pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SourceTransactionResponse {
    #[serde(rename = "operationId")]
    pub operation_id: String,
    pub signature: String,
    pub status: String,
}

impl SourceTransactionResponse {
    pub fn builder() -> SourceTransactionResponseBuilder {
        <SourceTransactionResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SourceTransactionResponseBuilder {
    operation_id: Option<String>,
    signature: Option<String>,
    status: Option<String>,
}

impl SourceTransactionResponseBuilder {
    pub fn operation_id(mut self, value: impl Into<String>) -> Self {
        self.operation_id = Some(value.into());
        self
    }

    pub fn signature(mut self, value: impl Into<String>) -> Self {
        self.signature = Some(value.into());
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SourceTransactionResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`operation_id`](SourceTransactionResponseBuilder::operation_id)
    /// - [`signature`](SourceTransactionResponseBuilder::signature)
    /// - [`status`](SourceTransactionResponseBuilder::status)
    pub fn build(self) -> Result<SourceTransactionResponse, BuildError> {
        Ok(SourceTransactionResponse {
            operation_id: self
                .operation_id
                .ok_or_else(|| BuildError::missing_field("operation_id"))?,
            signature: self
                .signature
                .ok_or_else(|| BuildError::missing_field("signature"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
