pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum ClFactoryKey {
    ClFactoryKeyCanonicalV3FeePpm(ClFactoryKeyCanonicalV3FeePpm),

    ClFactoryKeySlipstreamTickSpacing(ClFactoryKeySlipstreamTickSpacing),
}

impl ClFactoryKey {
    pub fn is_cl_factory_key_canonical_v3fee_ppm(&self) -> bool {
        matches!(self, Self::ClFactoryKeyCanonicalV3FeePpm(_))
    }

    pub fn is_cl_factory_key_slipstream_tick_spacing(&self) -> bool {
        matches!(self, Self::ClFactoryKeySlipstreamTickSpacing(_))
    }

    pub fn as_cl_factory_key_canonical_v3fee_ppm(&self) -> Option<&ClFactoryKeyCanonicalV3FeePpm> {
        match self {
            Self::ClFactoryKeyCanonicalV3FeePpm(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_cl_factory_key_canonical_v3fee_ppm(self) -> Option<ClFactoryKeyCanonicalV3FeePpm> {
        match self {
            Self::ClFactoryKeyCanonicalV3FeePpm(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_cl_factory_key_slipstream_tick_spacing(
        &self,
    ) -> Option<&ClFactoryKeySlipstreamTickSpacing> {
        match self {
            Self::ClFactoryKeySlipstreamTickSpacing(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_cl_factory_key_slipstream_tick_spacing(
        self,
    ) -> Option<ClFactoryKeySlipstreamTickSpacing> {
        match self {
            Self::ClFactoryKeySlipstreamTickSpacing(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for ClFactoryKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ClFactoryKeyCanonicalV3FeePpm(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::ClFactoryKeySlipstreamTickSpacing(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
