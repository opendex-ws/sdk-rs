pub use crate::prelude::*;

/// The current curated asset catalog. Assets keep the catalog source order.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ScannerCollectionsResponse {
    /// All assets in the requested collection. The list is not paginated.
    pub assets: Vec<ScannerCollectionAsset>,
}

impl ScannerCollectionsResponse {
    pub fn builder() -> ScannerCollectionsResponseBuilder {
        <ScannerCollectionsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerCollectionsResponseBuilder {
    assets: Option<Vec<ScannerCollectionAsset>>,
}

impl ScannerCollectionsResponseBuilder {
    pub fn assets(mut self, value: Vec<ScannerCollectionAsset>) -> Self {
        self.assets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerCollectionsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`assets`](ScannerCollectionsResponseBuilder::assets)
    pub fn build(self) -> Result<ScannerCollectionsResponse, BuildError> {
        Ok(ScannerCollectionsResponse {
            assets: self
                .assets
                .ok_or_else(|| BuildError::missing_field("assets"))?,
        })
    }
}
