pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum WsUpdateSourceNewCommandParams {
    ScannerPageSource(ScannerPageSource),

    MemepoolPageSource(MemepoolPageSource),
}

impl WsUpdateSourceNewCommandParams {
    pub fn is_scanner_page_source(&self) -> bool {
        matches!(self, Self::ScannerPageSource(_))
    }

    pub fn is_memepool_page_source(&self) -> bool {
        matches!(self, Self::MemepoolPageSource(_))
    }

    pub fn as_scanner_page_source(&self) -> Option<&ScannerPageSource> {
        match self {
            Self::ScannerPageSource(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_scanner_page_source(self) -> Option<ScannerPageSource> {
        match self {
            Self::ScannerPageSource(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_memepool_page_source(&self) -> Option<&MemepoolPageSource> {
        match self {
            Self::MemepoolPageSource(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_memepool_page_source(self) -> Option<MemepoolPageSource> {
        match self {
            Self::MemepoolPageSource(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for WsUpdateSourceNewCommandParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ScannerPageSource(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::MemepoolPageSource(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
