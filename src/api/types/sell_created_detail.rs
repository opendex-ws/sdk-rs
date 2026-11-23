pub use crate::prelude::*;

/// Details for a newly created sell operation, including its fixed `SELL` action, echoed request, and associated swap identifiers.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SellCreatedDetail {
    /// Identifies this detail as a sell operation; always `SELL`.
    pub action: SellCreatedDetailAction,
    /// Echo of the sell request, including the requested `pct`.
    pub request: SellTradeRequest,
    /// Swaps created for this sell. Use them to follow the later swap updates.
    #[serde(rename = "swapIds")]
    pub swap_ids: Vec<i64>,
}

impl SellCreatedDetail {
    pub fn builder() -> SellCreatedDetailBuilder {
        <SellCreatedDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SellCreatedDetailBuilder {
    action: Option<SellCreatedDetailAction>,
    request: Option<SellTradeRequest>,
    swap_ids: Option<Vec<i64>>,
}

impl SellCreatedDetailBuilder {
    pub fn action(mut self, value: SellCreatedDetailAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn request(mut self, value: SellTradeRequest) -> Self {
        self.request = Some(value);
        self
    }

    pub fn swap_ids(mut self, value: Vec<i64>) -> Self {
        self.swap_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SellCreatedDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](SellCreatedDetailBuilder::action)
    /// - [`request`](SellCreatedDetailBuilder::request)
    /// - [`swap_ids`](SellCreatedDetailBuilder::swap_ids)
    pub fn build(self) -> Result<SellCreatedDetail, BuildError> {
        Ok(SellCreatedDetail {
            action: self
                .action
                .ok_or_else(|| BuildError::missing_field("action"))?,
            request: self
                .request
                .ok_or_else(|| BuildError::missing_field("request"))?,
            swap_ids: self
                .swap_ids
                .ok_or_else(|| BuildError::missing_field("swap_ids"))?,
        })
    }
}
