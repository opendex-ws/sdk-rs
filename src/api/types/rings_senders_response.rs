pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsSendersResponse {
    pub rows: Vec<RingsSenderRow>,
}

impl RingsSendersResponse {
    pub fn builder() -> RingsSendersResponseBuilder {
        <RingsSendersResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsSendersResponseBuilder {
    rows: Option<Vec<RingsSenderRow>>,
}

impl RingsSendersResponseBuilder {
    pub fn rows(mut self, value: Vec<RingsSenderRow>) -> Self {
        self.rows = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsSendersResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rows`](RingsSendersResponseBuilder::rows)
    pub fn build(self) -> Result<RingsSendersResponse, BuildError> {
        Ok(RingsSendersResponse {
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
        })
    }
}
