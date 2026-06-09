pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradeIdResponse {
    #[serde(default)]
    pub id: i64,
}

impl TradeIdResponse {
    pub fn builder() -> TradeIdResponseBuilder {
        <TradeIdResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeIdResponseBuilder {
    id: Option<i64>,
}

impl TradeIdResponseBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeIdResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](TradeIdResponseBuilder::id)
    pub fn build(self) -> Result<TradeIdResponse, BuildError> {
        Ok(TradeIdResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
