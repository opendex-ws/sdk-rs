pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum WsUpdateSourceCompletedTradesCommandParams {
    CursorPageSource(CursorPageSource),

    GlobalBotTradesPageSource(GlobalBotTradesPageSource),
}

impl WsUpdateSourceCompletedTradesCommandParams {
    pub fn is_cursor_page_source(&self) -> bool {
        matches!(self, Self::CursorPageSource(_))
    }

    pub fn is_global_bot_trades_page_source(&self) -> bool {
        matches!(self, Self::GlobalBotTradesPageSource(_))
    }

    pub fn as_cursor_page_source(&self) -> Option<&CursorPageSource> {
        match self {
            Self::CursorPageSource(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_cursor_page_source(self) -> Option<CursorPageSource> {
        match self {
            Self::CursorPageSource(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_global_bot_trades_page_source(&self) -> Option<&GlobalBotTradesPageSource> {
        match self {
            Self::GlobalBotTradesPageSource(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_global_bot_trades_page_source(self) -> Option<GlobalBotTradesPageSource> {
        match self {
            Self::GlobalBotTradesPageSource(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for WsUpdateSourceCompletedTradesCommandParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CursorPageSource(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::GlobalBotTradesPageSource(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
