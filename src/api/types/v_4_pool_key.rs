pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct V4PoolKey {
    pub currency0: Address,
    pub currency1: Address,
    pub fee: i64,
    pub hooks: Address,
    #[serde(rename = "tickSpacing")]
    pub tick_spacing: i64,
}

impl V4PoolKey {
    pub fn builder() -> V4PoolKeyBuilder {
        <V4PoolKeyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct V4PoolKeyBuilder {
    currency0: Option<Address>,
    currency1: Option<Address>,
    fee: Option<i64>,
    hooks: Option<Address>,
    tick_spacing: Option<i64>,
}

impl V4PoolKeyBuilder {
    pub fn currency0(mut self, value: Address) -> Self {
        self.currency0 = Some(value);
        self
    }

    pub fn currency1(mut self, value: Address) -> Self {
        self.currency1 = Some(value);
        self
    }

    pub fn fee(mut self, value: i64) -> Self {
        self.fee = Some(value);
        self
    }

    pub fn hooks(mut self, value: Address) -> Self {
        self.hooks = Some(value);
        self
    }

    pub fn tick_spacing(mut self, value: i64) -> Self {
        self.tick_spacing = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`V4PoolKey`].
    /// This method will fail if any of the following fields are not set:
    /// - [`currency0`](V4PoolKeyBuilder::currency0)
    /// - [`currency1`](V4PoolKeyBuilder::currency1)
    /// - [`fee`](V4PoolKeyBuilder::fee)
    /// - [`hooks`](V4PoolKeyBuilder::hooks)
    /// - [`tick_spacing`](V4PoolKeyBuilder::tick_spacing)
    pub fn build(self) -> Result<V4PoolKey, BuildError> {
        Ok(V4PoolKey {
            currency0: self
                .currency0
                .ok_or_else(|| BuildError::missing_field("currency0"))?,
            currency1: self
                .currency1
                .ok_or_else(|| BuildError::missing_field("currency1"))?,
            fee: self.fee.ok_or_else(|| BuildError::missing_field("fee"))?,
            hooks: self
                .hooks
                .ok_or_else(|| BuildError::missing_field("hooks"))?,
            tick_spacing: self
                .tick_spacing
                .ok_or_else(|| BuildError::missing_field("tick_spacing"))?,
        })
    }
}
