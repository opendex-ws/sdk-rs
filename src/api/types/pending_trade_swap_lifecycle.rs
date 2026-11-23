pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "status")]
#[non_exhaustive]
pub enum PendingTradeSwapLifecycle {
    #[serde(rename = "PENDING")]
    #[non_exhaustive]
    Pending {
        #[serde(rename = "createdAt")]
        created_at: ReadableTimestamp,
    },

    #[serde(rename = "SUBMITTED")]
    #[non_exhaustive]
    Submitted {
        #[serde(rename = "createdAt")]
        created_at: ReadableTimestamp,
        #[serde(rename = "submittedAt")]
        submitted_at: ReadableTimestamp,
        #[serde(rename = "txHash")]
        #[serde(skip_serializing_if = "Option::is_none")]
        tx_hash: Option<String>,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl PendingTradeSwapLifecycle {
    pub fn pending(created_at: ReadableTimestamp) -> Self {
        Self::Pending { created_at }
    }

    pub fn submitted(created_at: ReadableTimestamp, submitted_at: ReadableTimestamp) -> Self {
        Self::Submitted {
            created_at,
            submitted_at,
            tx_hash: None,
        }
    }

    pub fn submitted_with_tx_hash(
        created_at: ReadableTimestamp,
        submitted_at: ReadableTimestamp,
        tx_hash: String,
    ) -> Self {
        Self::Submitted {
            created_at,
            submitted_at,
            tx_hash: Some(tx_hash),
        }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
