pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TokenSnapshotBaseLaunchOrigin {
    #[serde(rename = "chainId")]
    pub chain_id: i64,
    #[serde(rename = "launchMode")]
    pub launch_mode: LaunchMode,
    #[serde(rename = "platformType")]
    pub platform_type: VenueLabel,
    #[serde(rename = "ruleVersion")]
    pub rule_version: i64,
    #[serde(rename = "sourceAddress")]
    pub source_address: Address,
    pub stamp: EvidenceStamp,
    #[serde(rename = "tokenAddress")]
    pub token_address: Address,
}

impl TokenSnapshotBaseLaunchOrigin {
    pub fn builder() -> TokenSnapshotBaseLaunchOriginBuilder {
        <TokenSnapshotBaseLaunchOriginBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSnapshotBaseLaunchOriginBuilder {
    chain_id: Option<i64>,
    launch_mode: Option<LaunchMode>,
    platform_type: Option<VenueLabel>,
    rule_version: Option<i64>,
    source_address: Option<Address>,
    stamp: Option<EvidenceStamp>,
    token_address: Option<Address>,
}

impl TokenSnapshotBaseLaunchOriginBuilder {
    pub fn chain_id(mut self, value: i64) -> Self {
        self.chain_id = Some(value);
        self
    }

    pub fn launch_mode(mut self, value: LaunchMode) -> Self {
        self.launch_mode = Some(value);
        self
    }

    pub fn platform_type(mut self, value: VenueLabel) -> Self {
        self.platform_type = Some(value);
        self
    }

    pub fn rule_version(mut self, value: i64) -> Self {
        self.rule_version = Some(value);
        self
    }

    pub fn source_address(mut self, value: Address) -> Self {
        self.source_address = Some(value);
        self
    }

    pub fn stamp(mut self, value: EvidenceStamp) -> Self {
        self.stamp = Some(value);
        self
    }

    pub fn token_address(mut self, value: Address) -> Self {
        self.token_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenSnapshotBaseLaunchOrigin`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain_id`](TokenSnapshotBaseLaunchOriginBuilder::chain_id)
    /// - [`launch_mode`](TokenSnapshotBaseLaunchOriginBuilder::launch_mode)
    /// - [`platform_type`](TokenSnapshotBaseLaunchOriginBuilder::platform_type)
    /// - [`rule_version`](TokenSnapshotBaseLaunchOriginBuilder::rule_version)
    /// - [`source_address`](TokenSnapshotBaseLaunchOriginBuilder::source_address)
    /// - [`stamp`](TokenSnapshotBaseLaunchOriginBuilder::stamp)
    /// - [`token_address`](TokenSnapshotBaseLaunchOriginBuilder::token_address)
    pub fn build(self) -> Result<TokenSnapshotBaseLaunchOrigin, BuildError> {
        Ok(TokenSnapshotBaseLaunchOrigin {
            chain_id: self
                .chain_id
                .ok_or_else(|| BuildError::missing_field("chain_id"))?,
            launch_mode: self
                .launch_mode
                .ok_or_else(|| BuildError::missing_field("launch_mode"))?,
            platform_type: self
                .platform_type
                .ok_or_else(|| BuildError::missing_field("platform_type"))?,
            rule_version: self
                .rule_version
                .ok_or_else(|| BuildError::missing_field("rule_version"))?,
            source_address: self
                .source_address
                .ok_or_else(|| BuildError::missing_field("source_address"))?,
            stamp: self
                .stamp
                .ok_or_else(|| BuildError::missing_field("stamp"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
        })
    }
}
