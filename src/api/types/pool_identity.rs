pub use crate::prelude::*;

/// Complete physical identity of a pool, including its chain, manager or factory, tokens, and protocol parameters. V4 uses the full 32-byte pool identifier and exact pool key. Signed CL spacing is separate from a canonical V3 fee key. METRIC_V1 has its own provider, extensions, and generation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PoolIdentity {
    #[serde(rename = "chainId")]
    pub chain_id: i64,
    #[serde(rename = "clKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cl_key: Option<ClPoolKey>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub factory: Option<Address>,
    #[serde(rename = "feeStamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_stamp: Option<EvidenceStamp>,
    pub manager: Address,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric: Option<MetricPoolIdentity>,
    #[serde(rename = "observedFeePpm")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observed_fee_ppm: Option<i64>,
    #[serde(rename = "poolAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool_address: Option<Address>,
    /// Full contract address or bytes32 PoolId, never truncated.
    #[serde(rename = "poolId")]
    pub pool_id: String,
    pub protocol: RouterType,
    pub token0: Address,
    pub token1: Address,
    #[serde(rename = "v4Key")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub v4key: Option<V4PoolKey>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<VenueLabel>,
}

impl PoolIdentity {
    pub fn builder() -> PoolIdentityBuilder {
        <PoolIdentityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PoolIdentityBuilder {
    chain_id: Option<i64>,
    cl_key: Option<ClPoolKey>,
    factory: Option<Address>,
    fee_stamp: Option<EvidenceStamp>,
    manager: Option<Address>,
    metric: Option<MetricPoolIdentity>,
    observed_fee_ppm: Option<i64>,
    pool_address: Option<Address>,
    pool_id: Option<String>,
    protocol: Option<RouterType>,
    token0: Option<Address>,
    token1: Option<Address>,
    v4key: Option<V4PoolKey>,
    variant: Option<VenueLabel>,
}

impl PoolIdentityBuilder {
    pub fn chain_id(mut self, value: i64) -> Self {
        self.chain_id = Some(value);
        self
    }

    pub fn cl_key(mut self, value: ClPoolKey) -> Self {
        self.cl_key = Some(value);
        self
    }

    pub fn factory(mut self, value: Address) -> Self {
        self.factory = Some(value);
        self
    }

    pub fn fee_stamp(mut self, value: EvidenceStamp) -> Self {
        self.fee_stamp = Some(value);
        self
    }

    pub fn manager(mut self, value: Address) -> Self {
        self.manager = Some(value);
        self
    }

    pub fn metric(mut self, value: MetricPoolIdentity) -> Self {
        self.metric = Some(value);
        self
    }

    pub fn observed_fee_ppm(mut self, value: i64) -> Self {
        self.observed_fee_ppm = Some(value);
        self
    }

    pub fn pool_address(mut self, value: Address) -> Self {
        self.pool_address = Some(value);
        self
    }

    pub fn pool_id(mut self, value: impl Into<String>) -> Self {
        self.pool_id = Some(value.into());
        self
    }

    pub fn protocol(mut self, value: RouterType) -> Self {
        self.protocol = Some(value);
        self
    }

    pub fn token0(mut self, value: Address) -> Self {
        self.token0 = Some(value);
        self
    }

    pub fn token1(mut self, value: Address) -> Self {
        self.token1 = Some(value);
        self
    }

    pub fn v4key(mut self, value: V4PoolKey) -> Self {
        self.v4key = Some(value);
        self
    }

    pub fn variant(mut self, value: VenueLabel) -> Self {
        self.variant = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PoolIdentity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain_id`](PoolIdentityBuilder::chain_id)
    /// - [`manager`](PoolIdentityBuilder::manager)
    /// - [`pool_id`](PoolIdentityBuilder::pool_id)
    /// - [`protocol`](PoolIdentityBuilder::protocol)
    /// - [`token0`](PoolIdentityBuilder::token0)
    /// - [`token1`](PoolIdentityBuilder::token1)
    pub fn build(self) -> Result<PoolIdentity, BuildError> {
        Ok(PoolIdentity {
            chain_id: self
                .chain_id
                .ok_or_else(|| BuildError::missing_field("chain_id"))?,
            cl_key: self.cl_key,
            factory: self.factory,
            fee_stamp: self.fee_stamp,
            manager: self
                .manager
                .ok_or_else(|| BuildError::missing_field("manager"))?,
            metric: self.metric,
            observed_fee_ppm: self.observed_fee_ppm,
            pool_address: self.pool_address,
            pool_id: self
                .pool_id
                .ok_or_else(|| BuildError::missing_field("pool_id"))?,
            protocol: self
                .protocol
                .ok_or_else(|| BuildError::missing_field("protocol"))?,
            token0: self
                .token0
                .ok_or_else(|| BuildError::missing_field("token0"))?,
            token1: self
                .token1
                .ok_or_else(|| BuildError::missing_field("token1"))?,
            v4key: self.v4key,
            variant: self.variant,
        })
    }
}
