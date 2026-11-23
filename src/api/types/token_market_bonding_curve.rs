pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "state")]
#[non_exhaustive]
pub enum TokenMarketBondingCurve {
    #[non_exhaustive]
    Migrated {
        #[serde(rename = "migratedAtAgeSeconds")]
        migrated_at_age_seconds: i64,
        #[serde(rename = "migratedAtTimestamp")]
        migrated_at_timestamp: i64,
        #[serde(rename = "migratedAtTimestampStr")]
        migrated_at_timestamp_str: String,
        #[serde(rename = "migratedFromPairAddress")]
        migrated_from_pair_address: String,
        #[serde(rename = "migratedFromPlatformAddress")]
        migrated_from_platform_address: String,
        #[serde(rename = "migratedFromPlatformName")]
        migrated_from_platform_name: String,
        #[serde(rename = "migratedFromPlatformType")]
        migrated_from_platform_type: TokenMarketBondingCurveMigratedMigratedFromPlatformType,
        #[serde(rename = "progressPct")]
        #[serde(with = "crate::core::number_serializers")]
        progress_pct: f64,
    },

    #[non_exhaustive]
    Migrating {
        #[serde(rename = "progressPct")]
        #[serde(with = "crate::core::number_serializers")]
        progress_pct: f64,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl TokenMarketBondingCurve {
    pub fn migrated(
        migrated_at_age_seconds: i64,
        migrated_at_timestamp: i64,
        migrated_at_timestamp_str: String,
        migrated_from_pair_address: String,
        migrated_from_platform_address: String,
        migrated_from_platform_name: String,
        migrated_from_platform_type: TokenMarketBondingCurveMigratedMigratedFromPlatformType,
        progress_pct: f64,
    ) -> Self {
        Self::Migrated {
            migrated_at_age_seconds,
            migrated_at_timestamp,
            migrated_at_timestamp_str,
            migrated_from_pair_address,
            migrated_from_platform_address,
            migrated_from_platform_name,
            migrated_from_platform_type,
            progress_pct,
        }
    }

    pub fn migrating(progress_pct: f64) -> Self {
        Self::Migrating { progress_pct }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
