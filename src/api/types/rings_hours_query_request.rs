pub use crate::prelude::*;

/// Query parameters for rings_hours
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsHoursQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

impl RingsHoursQueryRequest {
    pub fn builder() -> RingsHoursQueryRequestBuilder {
        <RingsHoursQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsHoursQueryRequestBuilder {
    from: Option<String>,
    to: Option<String>,
}

impl RingsHoursQueryRequestBuilder {
    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RingsHoursQueryRequest`].
    pub fn build(self) -> Result<RingsHoursQueryRequest, BuildError> {
        Ok(RingsHoursQueryRequest {
            from: self.from,
            to: self.to,
        })
    }
}
