pub use crate::prelude::*;

/// Details of a trade target that was met, including the target and identifiers of its related swaps.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TargetMetDetail {
    /// Swaps the met target created. Repeats what `target` already carries.
    #[serde(rename = "swapIds")]
    pub swap_ids: Vec<i64>,
    /// The trade target that was met, including the time it was met and related swap identifiers.
    pub target: TradeMetTarget,
}

impl TargetMetDetail {
    pub fn builder() -> TargetMetDetailBuilder {
        <TargetMetDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TargetMetDetailBuilder {
    swap_ids: Option<Vec<i64>>,
    target: Option<TradeMetTarget>,
}

impl TargetMetDetailBuilder {
    pub fn swap_ids(mut self, value: Vec<i64>) -> Self {
        self.swap_ids = Some(value);
        self
    }

    pub fn target(mut self, value: TradeMetTarget) -> Self {
        self.target = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TargetMetDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`swap_ids`](TargetMetDetailBuilder::swap_ids)
    /// - [`target`](TargetMetDetailBuilder::target)
    pub fn build(self) -> Result<TargetMetDetail, BuildError> {
        Ok(TargetMetDetail {
            swap_ids: self
                .swap_ids
                .ok_or_else(|| BuildError::missing_field("swap_ids"))?,
            target: self
                .target
                .ok_or_else(|| BuildError::missing_field("target"))?,
        })
    }
}
