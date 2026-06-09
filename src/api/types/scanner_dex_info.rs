pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ScannerDexInfo {
    #[serde(rename = "dexPaid")]
    #[serde(default)]
    pub dex_paid: bool,
    pub platform: DexFilter,
    #[serde(rename = "routerAddress")]
    #[serde(default)]
    pub router_address: String,
}

impl ScannerDexInfo {
    pub fn builder() -> ScannerDexInfoBuilder {
        <ScannerDexInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerDexInfoBuilder {
    dex_paid: Option<bool>,
    platform: Option<DexFilter>,
    router_address: Option<String>,
}

impl ScannerDexInfoBuilder {
    pub fn dex_paid(mut self, value: bool) -> Self {
        self.dex_paid = Some(value);
        self
    }

    pub fn platform(mut self, value: DexFilter) -> Self {
        self.platform = Some(value);
        self
    }

    pub fn router_address(mut self, value: impl Into<String>) -> Self {
        self.router_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ScannerDexInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`dex_paid`](ScannerDexInfoBuilder::dex_paid)
    /// - [`platform`](ScannerDexInfoBuilder::platform)
    /// - [`router_address`](ScannerDexInfoBuilder::router_address)
    pub fn build(self) -> Result<ScannerDexInfo, BuildError> {
        Ok(ScannerDexInfo {
            dex_paid: self
                .dex_paid
                .ok_or_else(|| BuildError::missing_field("dex_paid"))?,
            platform: self
                .platform
                .ok_or_else(|| BuildError::missing_field("platform"))?,
            router_address: self
                .router_address
                .ok_or_else(|| BuildError::missing_field("router_address"))?,
        })
    }
}
