pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct ClFactoryKeyCanonicalV3FeePpm {
    pub canonical_v3fee_ppm: i64,
}

impl ClFactoryKeyCanonicalV3FeePpm {
    pub fn builder() -> ClFactoryKeyCanonicalV3FeePpmBuilder {
        <ClFactoryKeyCanonicalV3FeePpmBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ClFactoryKeyCanonicalV3FeePpmBuilder {
    canonical_v3fee_ppm: Option<i64>,
}

impl ClFactoryKeyCanonicalV3FeePpmBuilder {
    pub fn canonical_v3fee_ppm(mut self, value: i64) -> Self {
        self.canonical_v3fee_ppm = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ClFactoryKeyCanonicalV3FeePpm`].
    /// This method will fail if any of the following fields are not set:
    /// - [`canonical_v3fee_ppm`](ClFactoryKeyCanonicalV3FeePpmBuilder::canonical_v3fee_ppm)
    pub fn build(self) -> Result<ClFactoryKeyCanonicalV3FeePpm, BuildError> {
        Ok(ClFactoryKeyCanonicalV3FeePpm {
            canonical_v3fee_ppm: self
                .canonical_v3fee_ppm
                .ok_or_else(|| BuildError::missing_field("canonical_v3fee_ppm"))?,
        })
    }
}
