pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubmitAction {
    pub body: Withdraw3Action,
    pub method: String,
    pub path: String,
    #[serde(rename = "requestId")]
    pub request_id: String,
}

impl SubmitAction {
    pub fn builder() -> SubmitActionBuilder {
        <SubmitActionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubmitActionBuilder {
    body: Option<Withdraw3Action>,
    method: Option<String>,
    path: Option<String>,
    request_id: Option<String>,
}

impl SubmitActionBuilder {
    pub fn body(mut self, value: Withdraw3Action) -> Self {
        self.body = Some(value);
        self
    }

    pub fn method(mut self, value: impl Into<String>) -> Self {
        self.method = Some(value.into());
        self
    }

    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubmitAction`].
    /// This method will fail if any of the following fields are not set:
    /// - [`body`](SubmitActionBuilder::body)
    /// - [`method`](SubmitActionBuilder::method)
    /// - [`path`](SubmitActionBuilder::path)
    /// - [`request_id`](SubmitActionBuilder::request_id)
    pub fn build(self) -> Result<SubmitAction, BuildError> {
        Ok(SubmitAction {
            body: self.body.ok_or_else(|| BuildError::missing_field("body"))?,
            method: self
                .method
                .ok_or_else(|| BuildError::missing_field("method"))?,
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
            request_id: self
                .request_id
                .ok_or_else(|| BuildError::missing_field("request_id"))?,
        })
    }
}
