pub use crate::prelude::*;

/// Query parameters for profiles_get
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProfilesGetQueryRequest {
    /// Window for `stats`. Defaults to `SEVEN_DAY`.
    #[serde(rename = "timeRange")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_range: Option<WalletTimeRange>,
    /// Chain to read. Defaults to `SOL`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
}

impl ProfilesGetQueryRequest {
    pub fn builder() -> ProfilesGetQueryRequestBuilder {
        <ProfilesGetQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfilesGetQueryRequestBuilder {
    time_range: Option<WalletTimeRange>,
    chain: Option<Chain>,
}

impl ProfilesGetQueryRequestBuilder {
    pub fn time_range(mut self, value: WalletTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfilesGetQueryRequest`].
    pub fn build(self) -> Result<ProfilesGetQueryRequest, BuildError> {
        Ok(ProfilesGetQueryRequest {
            time_range: self.time_range,
            chain: self.chain,
        })
    }
}

