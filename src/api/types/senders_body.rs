pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SendersBody {
    pub rows: Vec<RingsSenderRow>,
}

impl SendersBody {
    pub fn builder() -> SendersBodyBuilder {
        <SendersBodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SendersBodyBuilder {
    rows: Option<Vec<RingsSenderRow>>,
}

impl SendersBodyBuilder {
    pub fn rows(mut self, value: Vec<RingsSenderRow>) -> Self {
        self.rows = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SendersBody`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rows`](SendersBodyBuilder::rows)
    pub fn build(self) -> Result<SendersBody, BuildError> {
        Ok(SendersBody {
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
        })
    }
}
