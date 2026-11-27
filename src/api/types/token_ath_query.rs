pub use crate::prelude::*;

/// Optional start of the token’s all-time-high window, in Unix epoch seconds. Omit `since`, or send a blank value, to use the resolved token’s primary-pair creation time. An explicit `0` remains epoch zero and does not select that default.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenAthQuery {
    /// Optional Unix epoch timestamp in seconds marking the ATH window start. Omit `since` or send `since=` to use the resolved token’s primary-pair creation time; `0` explicitly selects the Unix epoch. Malformed or unrepresentable values, including literal `null`, return HTTP 400. The lookup uses a minute-aligned boundary derived from this timestamp, while the response’s `sinceTimestamp` reports the supplied or default instant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<i64>,
}

impl TokenAthQuery {
    pub fn builder() -> TokenAthQueryBuilder {
        <TokenAthQueryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenAthQueryBuilder {
    since: Option<i64>,
}

impl TokenAthQueryBuilder {
    pub fn since(mut self, value: i64) -> Self {
        self.since = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenAthQuery`].
    pub fn build(self) -> Result<TokenAthQuery, BuildError> {
        Ok(TokenAthQuery {
            since: self.since,
        })
    }
}
