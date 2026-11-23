pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CustomSignalGeneratedEnumSchemaXOpendexNormalization {
    #[serde(rename = "trim-unicode-whitespace-then-nfc")]
    TrimUnicodeWhitespaceThenNfc,
}
impl fmt::Display for CustomSignalGeneratedEnumSchemaXOpendexNormalization {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TrimUnicodeWhitespaceThenNfc => "trim-unicode-whitespace-then-nfc",
        };
        write!(f, "{}", s)
    }
}
