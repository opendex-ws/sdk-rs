pub use crate::prelude::*;

/// One curated asset and its available market variants.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ScannerCollectionAsset {
    /// Stable catalog identity for the asset.
    #[serde(rename = "assetId")]
    pub asset_id: String,
    /// Public collection that contains this asset.
    pub category: ScannerCollectionAssetCategory,
    /// Avatar image ID, such as `collections:logos/prestocks/spacex.png` or
    /// `collections:mint:<mint>`. Pass it to `/v2/avatar/{photoId}`. When no supported
    /// logo is available, uses the primary mint, then the first usable variant mint.
    /// Null when neither a supported logo nor a usable mint is available.
    #[serde(rename = "imageUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    /// Display name, when the catalog provides one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "primaryVariant")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_variant: Option<ScannerCollectionVariant>,
    /// Display ticker, when the catalog provides one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    /// Every available representation of the asset, in catalog source order.
    pub variants: Vec<ScannerCollectionVariant>,
}

impl ScannerCollectionAsset {
    pub fn builder() -> ScannerCollectionAssetBuilder {
        <ScannerCollectionAssetBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerCollectionAssetBuilder {
    asset_id: Option<String>,
    category: Option<ScannerCollectionAssetCategory>,
    image_url: Option<String>,
    name: Option<String>,
    primary_variant: Option<ScannerCollectionVariant>,
    symbol: Option<String>,
    variants: Option<Vec<ScannerCollectionVariant>>,
}

impl ScannerCollectionAssetBuilder {
    pub fn asset_id(mut self, value: impl Into<String>) -> Self {
        self.asset_id = Some(value.into());
        self
    }

    pub fn category(mut self, value: ScannerCollectionAssetCategory) -> Self {
        self.category = Some(value);
        self
    }

    pub fn image_url(mut self, value: impl Into<String>) -> Self {
        self.image_url = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn primary_variant(mut self, value: ScannerCollectionVariant) -> Self {
        self.primary_variant = Some(value);
        self
    }

    pub fn symbol(mut self, value: impl Into<String>) -> Self {
        self.symbol = Some(value.into());
        self
    }

    pub fn variants(mut self, value: Vec<ScannerCollectionVariant>) -> Self {
        self.variants = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerCollectionAsset`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset_id`](ScannerCollectionAssetBuilder::asset_id)
    /// - [`category`](ScannerCollectionAssetBuilder::category)
    /// - [`variants`](ScannerCollectionAssetBuilder::variants)
    pub fn build(self) -> Result<ScannerCollectionAsset, BuildError> {
        Ok(ScannerCollectionAsset {
            asset_id: self
                .asset_id
                .ok_or_else(|| BuildError::missing_field("asset_id"))?,
            category: self
                .category
                .ok_or_else(|| BuildError::missing_field("category"))?,
            image_url: self.image_url,
            name: self.name,
            primary_variant: self.primary_variant,
            symbol: self.symbol,
            variants: self
                .variants
                .ok_or_else(|| BuildError::missing_field("variants"))?,
        })
    }
}
