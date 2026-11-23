pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReceiversBody {
    pub rows: Vec<RingsReceiverRow>,
}

impl ReceiversBody {
    pub fn builder() -> ReceiversBodyBuilder {
        <ReceiversBodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceiversBodyBuilder {
    rows: Option<Vec<RingsReceiverRow>>,
}

impl ReceiversBodyBuilder {
    pub fn rows(mut self, value: Vec<RingsReceiverRow>) -> Self {
        self.rows = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceiversBody`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rows`](ReceiversBodyBuilder::rows)
    pub fn build(self) -> Result<ReceiversBody, BuildError> {
        Ok(ReceiversBody {
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
        })
    }
}
