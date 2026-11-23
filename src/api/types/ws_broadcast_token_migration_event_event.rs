pub use crate::prelude::*;

/// Event type for this frame; always `TOKEN_MIGRATION`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTokenMigrationEventEvent {
    #[serde(rename = "TOKEN_MIGRATION")]
    TokenMigration,
}
impl fmt::Display for WsBroadcastTokenMigrationEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenMigration => "TOKEN_MIGRATION",
        };
        write!(f, "{}", s)
    }
}
