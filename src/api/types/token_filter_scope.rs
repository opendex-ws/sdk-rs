pub use crate::prelude::*;

/// Optional filters that restrict scanner results by chain, trading platform, and graduation status.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenFilterScope {
    /// Chains to include. An empty list means all chains.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Vec<Chain>>,
    /// Select current pool display venues, independently of token launch origin. Values within this list use OR; separate filter dimensions use AND. Null, omitted, or empty lists do not restrict this dimension.
    #[serde(rename = "currentVenues")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_venues: Option<Vec<PlatformType>>,
    /// Which tokens to include: `all`, `onlyGraduated`, or `ignoreGraduated`. Defaults to `all`. The trenches phases set this themselves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graduation: Option<ScannerGraduation>,
    /// Select verified token launch origins, independently of the current pool venue. Missing origin cannot match a selected origin. Values within this list use OR; separate filter dimensions use AND. Null, omitted, or empty lists do not restrict this dimension.
    #[serde(rename = "launchOrigins")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launch_origins: Option<Vec<PlatformType>>,
    /// Platforms to include, launchpads as well as routers. An empty list means all platforms.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platforms: Option<Vec<PlatformType>>,
}

impl TokenFilterScope {
    pub fn builder() -> TokenFilterScopeBuilder {
        <TokenFilterScopeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenFilterScopeBuilder {
    chain: Option<Vec<Chain>>,
    current_venues: Option<Vec<PlatformType>>,
    graduation: Option<ScannerGraduation>,
    launch_origins: Option<Vec<PlatformType>>,
    platforms: Option<Vec<PlatformType>>,
}

impl TokenFilterScopeBuilder {
    pub fn chain(mut self, value: Vec<Chain>) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn current_venues(mut self, value: Vec<PlatformType>) -> Self {
        self.current_venues = Some(value);
        self
    }

    pub fn graduation(mut self, value: ScannerGraduation) -> Self {
        self.graduation = Some(value);
        self
    }

    pub fn launch_origins(mut self, value: Vec<PlatformType>) -> Self {
        self.launch_origins = Some(value);
        self
    }

    pub fn platforms(mut self, value: Vec<PlatformType>) -> Self {
        self.platforms = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenFilterScope`].
    pub fn build(self) -> Result<TokenFilterScope, BuildError> {
        Ok(TokenFilterScope {
            chain: self.chain,
            current_venues: self.current_venues,
            graduation: self.graduation,
            launch_origins: self.launch_origins,
            platforms: self.platforms,
        })
    }
}
