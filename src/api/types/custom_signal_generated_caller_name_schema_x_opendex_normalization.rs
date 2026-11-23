pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CustomSignalGeneratedCallerNameSchemaXOpendexNormalization {
    #[serde(rename = "trim-unicode-whitespace-then-nfc")]
    TrimUnicodeWhitespaceThenNfc,
}
impl fmt::Display for CustomSignalGeneratedCallerNameSchemaXOpendexNormalization {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TrimUnicodeWhitespaceThenNfc => "trim-unicode-whitespace-then-nfc",
        };
        write!(f, "{}", s)
    }
}
