pub use crate::prelude::*;

/// One tradable or issued representation of a curated asset.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ScannerCollectionVariant {
    /// Issuer name, when relevant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuer: Option<String>,
    /// Issuer website, when available.
    #[serde(rename = "issuerUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuer_url: Option<String>,
    /// Variant form, such as native, wrapped, stablecoin, ETF, or tokenized equity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Short variant label used to distinguish it from other variants.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Catalog liquidity classification.
    #[serde(rename = "liquidityTier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub liquidity_tier: Option<String>,
    /// Variant display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Redemption classification for stock variants, when relevant.
    #[serde(rename = "stockVariantTier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stock_variant_tier: Option<String>,
    /// Variant ticker, when different from or more specific than the asset ticker.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    /// Additional catalog labels for discovery and display.
    pub tags: Vec<String>,
    /// On-chain mint or contract address, when the variant has one.
    #[serde(rename = "tokenAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_address: Option<String>,
    /// Catalog trust classification.
    #[serde(rename = "trustTier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trust_tier: Option<String>,
    /// Stable catalog identity for this variant.
    #[serde(rename = "variantId")]
    pub variant_id: String,
}

impl ScannerCollectionVariant {
    pub fn builder() -> ScannerCollectionVariantBuilder {
        <ScannerCollectionVariantBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerCollectionVariantBuilder {
    issuer: Option<String>,
    issuer_url: Option<String>,
    kind: Option<String>,
    label: Option<String>,
    liquidity_tier: Option<String>,
    name: Option<String>,
    stock_variant_tier: Option<String>,
    symbol: Option<String>,
    tags: Option<Vec<String>>,
    token_address: Option<String>,
    trust_tier: Option<String>,
    variant_id: Option<String>,
}

impl ScannerCollectionVariantBuilder {
    pub fn issuer(mut self, value: impl Into<String>) -> Self {
        self.issuer = Some(value.into());
        self
    }

    pub fn issuer_url(mut self, value: impl Into<String>) -> Self {
        self.issuer_url = Some(value.into());
        self
    }

    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = Some(value.into());
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn liquidity_tier(mut self, value: impl Into<String>) -> Self {
        self.liquidity_tier = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn stock_variant_tier(mut self, value: impl Into<String>) -> Self {
        self.stock_variant_tier = Some(value.into());
        self
    }

    pub fn symbol(mut self, value: impl Into<String>) -> Self {
        self.symbol = Some(value.into());
        self
    }

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    pub fn trust_tier(mut self, value: impl Into<String>) -> Self {
        self.trust_tier = Some(value.into());
        self
    }

    pub fn variant_id(mut self, value: impl Into<String>) -> Self {
        self.variant_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ScannerCollectionVariant`].
    /// This method will fail if any of the following fields are not set:
    /// - [`tags`](ScannerCollectionVariantBuilder::tags)
    /// - [`variant_id`](ScannerCollectionVariantBuilder::variant_id)
    pub fn build(self) -> Result<ScannerCollectionVariant, BuildError> {
        Ok(ScannerCollectionVariant {
            issuer: self.issuer,
            issuer_url: self.issuer_url,
            kind: self.kind,
            label: self.label,
            liquidity_tier: self.liquidity_tier,
            name: self.name,
            stock_variant_tier: self.stock_variant_tier,
            symbol: self.symbol,
            tags: self.tags.ok_or_else(|| BuildError::missing_field("tags"))?,
            token_address: self.token_address,
            trust_tier: self.trust_tier,
            variant_id: self
                .variant_id
                .ok_or_else(|| BuildError::missing_field("variant_id"))?,
        })
    }
}
