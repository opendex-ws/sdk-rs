pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum ScannerSearchMode {
    ScannerQueryMode(ScannerQueryMode),

    ScannerLookupMode(ScannerLookupMode),
}

impl ScannerSearchMode {
    pub fn is_scanner_query_mode(&self) -> bool {
        matches!(self, Self::ScannerQueryMode(_))
    }

    pub fn is_scanner_lookup_mode(&self) -> bool {
        matches!(self, Self::ScannerLookupMode(_))
    }

    pub fn as_scanner_query_mode(&self) -> Option<&ScannerQueryMode> {
        match self {
            Self::ScannerQueryMode(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_scanner_query_mode(self) -> Option<ScannerQueryMode> {
        match self {
            Self::ScannerQueryMode(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_scanner_lookup_mode(&self) -> Option<&ScannerLookupMode> {
        match self {
            Self::ScannerLookupMode(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_scanner_lookup_mode(self) -> Option<ScannerLookupMode> {
        match self {
            Self::ScannerLookupMode(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for ScannerSearchMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ScannerQueryMode(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::ScannerLookupMode(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
