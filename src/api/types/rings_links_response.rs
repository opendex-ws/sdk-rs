pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsLinksResponse {
    pub precision: RingsLinksPrecision,
    pub rows: Vec<RingsLinkRow>,
}

impl RingsLinksResponse {
    pub fn builder() -> RingsLinksResponseBuilder {
        <RingsLinksResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsLinksResponseBuilder {
    precision: Option<RingsLinksPrecision>,
    rows: Option<Vec<RingsLinkRow>>,
}

impl RingsLinksResponseBuilder {
    pub fn precision(mut self, value: RingsLinksPrecision) -> Self {
        self.precision = Some(value);
        self
    }

    pub fn rows(mut self, value: Vec<RingsLinkRow>) -> Self {
        self.rows = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsLinksResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`precision`](RingsLinksResponseBuilder::precision)
    /// - [`rows`](RingsLinksResponseBuilder::rows)
    pub fn build(self) -> Result<RingsLinksResponse, BuildError> {
        Ok(RingsLinksResponse {
            precision: self
                .precision
                .ok_or_else(|| BuildError::missing_field("precision"))?,
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
        })
    }
}
