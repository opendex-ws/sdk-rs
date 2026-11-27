pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsReceiversResponse {
    pub rows: Vec<RingsReceiverRow>,
}

impl RingsReceiversResponse {
    pub fn builder() -> RingsReceiversResponseBuilder {
        <RingsReceiversResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsReceiversResponseBuilder {
    rows: Option<Vec<RingsReceiverRow>>,
}

impl RingsReceiversResponseBuilder {
    pub fn rows(mut self, value: Vec<RingsReceiverRow>) -> Self {
        self.rows = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsReceiversResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rows`](RingsReceiversResponseBuilder::rows)
    pub fn build(self) -> Result<RingsReceiversResponse, BuildError> {
        Ok(RingsReceiversResponse {
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
        })
    }
}
