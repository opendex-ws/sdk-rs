pub use crate::prelude::*;

/// Query parameters for rings_links
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsLinksQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(rename = "minLabel")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_label: Option<RingLinkLabel>,
}

impl RingsLinksQueryRequest {
    pub fn builder() -> RingsLinksQueryRequestBuilder {
        <RingsLinksQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsLinksQueryRequestBuilder {
    from: Option<String>,
    to: Option<String>,
    min_label: Option<RingLinkLabel>,
}

impl RingsLinksQueryRequestBuilder {
    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    pub fn min_label(mut self, value: RingLinkLabel) -> Self {
        self.min_label = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsLinksQueryRequest`].
    pub fn build(self) -> Result<RingsLinksQueryRequest, BuildError> {
        Ok(RingsLinksQueryRequest {
            from: self.from,
            to: self.to,
            min_label: self.min_label,
        })
    }
}
