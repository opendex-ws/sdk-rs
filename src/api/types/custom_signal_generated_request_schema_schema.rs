pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CustomSignalGeneratedRequestSchemaSchema {
    #[serde(rename = "https://json-schema.org/draft/2020-12/schema")]
    HttpsJsonSchemaOrgDraft202012Schema,
}
impl fmt::Display for CustomSignalGeneratedRequestSchemaSchema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::HttpsJsonSchemaOrgDraft202012Schema => {
                "https://json-schema.org/draft/2020-12/schema"
            }
        };
        write!(f, "{}", s)
    }
}
