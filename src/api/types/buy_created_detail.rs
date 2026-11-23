pub use crate::prelude::*;

/// Details emitted for a `BUY_CREATED` update, identifying the BUY action, associated buy intent, created swap IDs, and any settings reported with the update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BuyCreatedDetail {
    /// The action this result reports. Always `BUY`.
    pub action: BuyCreatedDetailAction,
    /// Settings applied to the buy. `BUY_CREATED` never sends it, so its absence says nothing about the defaults used.
    #[serde(rename = "appliedSettings")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applied_settings: Option<BuyCreatedDetailAppliedSettings>,
    /// The buy intent this result came from.
    pub request: PendingBuyIntent,
    /// Swaps created for this buy. These are 64-bit integers, so keep their precision.
    #[serde(rename = "swapIds")]
    pub swap_ids: Vec<i64>,
}

impl BuyCreatedDetail {
    pub fn builder() -> BuyCreatedDetailBuilder {
        <BuyCreatedDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BuyCreatedDetailBuilder {
    action: Option<BuyCreatedDetailAction>,
    applied_settings: Option<BuyCreatedDetailAppliedSettings>,
    request: Option<PendingBuyIntent>,
    swap_ids: Option<Vec<i64>>,
}

impl BuyCreatedDetailBuilder {
    pub fn action(mut self, value: BuyCreatedDetailAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn applied_settings(mut self, value: BuyCreatedDetailAppliedSettings) -> Self {
        self.applied_settings = Some(value);
        self
    }

    pub fn request(mut self, value: PendingBuyIntent) -> Self {
        self.request = Some(value);
        self
    }

    pub fn swap_ids(mut self, value: Vec<i64>) -> Self {
        self.swap_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BuyCreatedDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](BuyCreatedDetailBuilder::action)
    /// - [`request`](BuyCreatedDetailBuilder::request)
    /// - [`swap_ids`](BuyCreatedDetailBuilder::swap_ids)
    pub fn build(self) -> Result<BuyCreatedDetail, BuildError> {
        Ok(BuyCreatedDetail {
            action: self
                .action
                .ok_or_else(|| BuildError::missing_field("action"))?,
            applied_settings: self.applied_settings,
            request: self
                .request
                .ok_or_else(|| BuildError::missing_field("request"))?,
            swap_ids: self
                .swap_ids
                .ok_or_else(|| BuildError::missing_field("swap_ids"))?,
        })
    }
}
