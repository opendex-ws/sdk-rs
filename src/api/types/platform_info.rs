pub use crate::prelude::*;

/// Identifies the trading platform associated with an object by its type, display name, and address.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PlatformInfo {
    /// Address of the router or platform program behind the venue. For a launchpad, this is the address of the router it runs on.
    #[serde(rename = "platformAddress")]
    pub platform_address: String,
    /// Display name of the platform, such as `Let's Bonk` or `Raydium`.
    #[serde(rename = "platformName")]
    pub platform_name: String,
    /// Where the pair trades. A token launched on a bonding-curve launchpad reports that launchpad rather than the router underneath it: `LETS_BONK` runs on `RAYDIUM_LAUNCH`, and `BELIEVE`, `BAGS`, and `PRINTR` run on `METEORA_BONDING_CURVE`.
    #[serde(rename = "platformType")]
    pub platform_type: PlatformInfoPlatformType,
}

impl PlatformInfo {
    pub fn builder() -> PlatformInfoBuilder {
        <PlatformInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PlatformInfoBuilder {
    platform_address: Option<String>,
    platform_name: Option<String>,
    platform_type: Option<PlatformInfoPlatformType>,
}

impl PlatformInfoBuilder {
    pub fn platform_address(mut self, value: impl Into<String>) -> Self {
        self.platform_address = Some(value.into());
        self
    }

    pub fn platform_name(mut self, value: impl Into<String>) -> Self {
        self.platform_name = Some(value.into());
        self
    }

    pub fn platform_type(mut self, value: PlatformInfoPlatformType) -> Self {
        self.platform_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PlatformInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`platform_address`](PlatformInfoBuilder::platform_address)
    /// - [`platform_name`](PlatformInfoBuilder::platform_name)
    /// - [`platform_type`](PlatformInfoBuilder::platform_type)
    pub fn build(self) -> Result<PlatformInfo, BuildError> {
        Ok(PlatformInfo {
            platform_address: self
                .platform_address
                .ok_or_else(|| BuildError::missing_field("platform_address"))?,
            platform_name: self
                .platform_name
                .ok_or_else(|| BuildError::missing_field("platform_name"))?,
            platform_type: self
                .platform_type
                .ok_or_else(|| BuildError::missing_field("platform_type"))?,
        })
    }
}
