pub use crate::prelude::*;

/// Canonical fee keys and signed spacing keys are different identities.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ClPoolKey {
    #[serde(rename = "factoryKey")]
    pub factory_key: ClFactoryKey,
    #[serde(rename = "feeModel")]
    pub fee_model: String,
}

impl ClPoolKey {
    pub fn builder() -> ClPoolKeyBuilder {
        <ClPoolKeyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ClPoolKeyBuilder {
    factory_key: Option<ClFactoryKey>,
    fee_model: Option<String>,
}

impl ClPoolKeyBuilder {
    pub fn factory_key(mut self, value: ClFactoryKey) -> Self {
        self.factory_key = Some(value);
        self
    }

    pub fn fee_model(mut self, value: impl Into<String>) -> Self {
        self.fee_model = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ClPoolKey`].
    /// This method will fail if any of the following fields are not set:
    /// - [`factory_key`](ClPoolKeyBuilder::factory_key)
    /// - [`fee_model`](ClPoolKeyBuilder::fee_model)
    pub fn build(self) -> Result<ClPoolKey, BuildError> {
        Ok(ClPoolKey {
            factory_key: self
                .factory_key
                .ok_or_else(|| BuildError::missing_field("factory_key"))?,
            fee_model: self
                .fee_model
                .ok_or_else(|| BuildError::missing_field("fee_model"))?,
        })
    }
}
