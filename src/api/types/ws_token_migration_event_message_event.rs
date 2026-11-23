pub use crate::prelude::*;

/// Event type. Always `TOKEN_MIGRATION`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTokenMigrationEventMessageEvent {
    #[serde(rename = "TOKEN_MIGRATION")]
    TokenMigration,
}
impl fmt::Display for WsTokenMigrationEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenMigration => "TOKEN_MIGRATION",
        };
        write!(f, "{}", s)
    }
}
