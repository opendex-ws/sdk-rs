pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsLinksPrecision {
    #[serde(rename = "confirmedByTransfer")]
    pub confirmed_by_transfer: i64,
    pub labeled: i64,
}

impl RingsLinksPrecision {
    pub fn builder() -> RingsLinksPrecisionBuilder {
        <RingsLinksPrecisionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsLinksPrecisionBuilder {
    confirmed_by_transfer: Option<i64>,
    labeled: Option<i64>,
}

impl RingsLinksPrecisionBuilder {
    pub fn confirmed_by_transfer(mut self, value: i64) -> Self {
        self.confirmed_by_transfer = Some(value);
        self
    }

    pub fn labeled(mut self, value: i64) -> Self {
        self.labeled = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsLinksPrecision`].
    /// This method will fail if any of the following fields are not set:
    /// - [`confirmed_by_transfer`](RingsLinksPrecisionBuilder::confirmed_by_transfer)
    /// - [`labeled`](RingsLinksPrecisionBuilder::labeled)
    pub fn build(self) -> Result<RingsLinksPrecision, BuildError> {
        Ok(RingsLinksPrecision {
            confirmed_by_transfer: self
                .confirmed_by_transfer
                .ok_or_else(|| BuildError::missing_field("confirmed_by_transfer"))?,
            labeled: self
                .labeled
                .ok_or_else(|| BuildError::missing_field("labeled"))?,
        })
    }
}
