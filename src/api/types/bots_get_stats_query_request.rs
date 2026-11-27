pub use crate::prelude::*;

/// Query parameters for bots_get_stats
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotsGetStatsQueryRequest {
    /// Only return rows from this source family. Omit it to include every family.
    #[serde(rename = "sourceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_type: Option<CallerSource>,
    /// Only count bots on this chain. Omit it to include every chain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
}

impl BotsGetStatsQueryRequest {
    pub fn builder() -> BotsGetStatsQueryRequestBuilder {
        <BotsGetStatsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotsGetStatsQueryRequestBuilder {
    source_type: Option<CallerSource>,
    chain: Option<Chain>,
}

impl BotsGetStatsQueryRequestBuilder {
    pub fn source_type(mut self, value: CallerSource) -> Self {
        self.source_type = Some(value);
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotsGetStatsQueryRequest`].
    pub fn build(self) -> Result<BotsGetStatsQueryRequest, BuildError> {
        Ok(BotsGetStatsQueryRequest {
            source_type: self.source_type,
            chain: self.chain,
        })
    }
}

