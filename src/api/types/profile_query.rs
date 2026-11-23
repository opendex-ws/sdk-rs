pub use crate::prelude::*;

/// Query params for `GET /v2/profiles/{source}/{handle}`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProfileQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    #[serde(rename = "timeRange")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_range: Option<WalletTimeRange>,
}

impl ProfileQuery {
    pub fn builder() -> ProfileQueryBuilder {
        <ProfileQueryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileQueryBuilder {
    chain: Option<Chain>,
    time_range: Option<WalletTimeRange>,
}

impl ProfileQueryBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn time_range(mut self, value: WalletTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileQuery`].
    pub fn build(self) -> Result<ProfileQuery, BuildError> {
        Ok(ProfileQuery {
            chain: self.chain,
            time_range: self.time_range,
        })
    }
}
