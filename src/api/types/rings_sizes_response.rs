pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RingsSizesResponse {
    pub asset: RingsSizesResponseAsset,
    pub buckets: Vec<RingsSizeBucket>,
}

impl RingsSizesResponse {
    pub fn builder() -> RingsSizesResponseBuilder {
        <RingsSizesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsSizesResponseBuilder {
    asset: Option<RingsSizesResponseAsset>,
    buckets: Option<Vec<RingsSizeBucket>>,
}

impl RingsSizesResponseBuilder {
    pub fn asset(mut self, value: RingsSizesResponseAsset) -> Self {
        self.asset = Some(value);
        self
    }

    pub fn buckets(mut self, value: Vec<RingsSizeBucket>) -> Self {
        self.buckets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsSizesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset`](RingsSizesResponseBuilder::asset)
    /// - [`buckets`](RingsSizesResponseBuilder::buckets)
    pub fn build(self) -> Result<RingsSizesResponse, BuildError> {
        Ok(RingsSizesResponse {
            asset: self
                .asset
                .ok_or_else(|| BuildError::missing_field("asset"))?,
            buckets: self
                .buckets
                .ok_or_else(|| BuildError::missing_field("buckets"))?,
        })
    }
}
