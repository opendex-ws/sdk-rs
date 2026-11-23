pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CustomSignalGeneratedEnumSchemaXOpendexEnumMatch {
    #[serde(rename = "trim-nfc-then-unicode-default-case-fold")]
    TrimNfcThenUnicodeDefaultCaseFold,
}
impl fmt::Display for CustomSignalGeneratedEnumSchemaXOpendexEnumMatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TrimNfcThenUnicodeDefaultCaseFold => "trim-nfc-then-unicode-default-case-fold",
        };
        write!(f, "{}", s)
    }
}
