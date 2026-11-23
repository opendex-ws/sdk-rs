pub use crate::prelude::*;

/// Request options for an authenticated `page:user` WebSocket subscription. All six user-page sources—`profile`, `wallets`, `favourites`, `settings`, `referralCode`, and `commissionsSummary`—are resolved regardless of which source entries are provided.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UserPageRequest {
    /// Optional source configuration for `page:user`. It may contain only `profile`, `wallets`, `favourites`, `settings`, `referralCode`, and `commissionsSummary`. Omission, `{}`, and `null` source entries all use the default source behavior; providing or omitting an entry does not disable it. Unknown properties are rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<UserPageSources>,
}

impl UserPageRequest {
    pub fn builder() -> UserPageRequestBuilder {
        <UserPageRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserPageRequestBuilder {
    sources: Option<UserPageSources>,
}

impl UserPageRequestBuilder {
    pub fn sources(mut self, value: UserPageSources) -> Self {
        self.sources = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserPageRequest`].
    pub fn build(self) -> Result<UserPageRequest, BuildError> {
        Ok(UserPageRequest {
            sources: self.sources,
        })
    }
}
