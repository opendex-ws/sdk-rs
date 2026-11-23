pub use crate::prelude::*;

/// Optional independent filters for bot statistics. Omit either field or set it to `null` to leave that dimension unfiltered.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotsStatsPageSource {
    /// Count only bots on this chain. Omit it for every chain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// Count only bots following this kind of source. Omit it for every kind.
    #[serde(rename = "sourceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_type: Option<CallerSource>,
}

impl BotsStatsPageSource {
    pub fn builder() -> BotsStatsPageSourceBuilder {
        <BotsStatsPageSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotsStatsPageSourceBuilder {
    chain: Option<Chain>,
    source_type: Option<CallerSource>,
}

impl BotsStatsPageSourceBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn source_type(mut self, value: CallerSource) -> Self {
        self.source_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotsStatsPageSource`].
    pub fn build(self) -> Result<BotsStatsPageSource, BuildError> {
        Ok(BotsStatsPageSource {
            chain: self.chain,
            source_type: self.source_type,
        })
    }
}
