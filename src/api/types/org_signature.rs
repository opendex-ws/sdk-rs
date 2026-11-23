pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct OrgSignature {
    #[serde(rename = "keyId")]
    pub key_id: String,
    pub sig: String,
    pub ts: i64,
}

impl OrgSignature {
    pub fn builder() -> OrgSignatureBuilder {
        <OrgSignatureBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OrgSignatureBuilder {
    key_id: Option<String>,
    sig: Option<String>,
    ts: Option<i64>,
}

impl OrgSignatureBuilder {
    pub fn key_id(mut self, value: impl Into<String>) -> Self {
        self.key_id = Some(value.into());
        self
    }

    pub fn sig(mut self, value: impl Into<String>) -> Self {
        self.sig = Some(value.into());
        self
    }

    pub fn ts(mut self, value: i64) -> Self {
        self.ts = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`OrgSignature`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key_id`](OrgSignatureBuilder::key_id)
    /// - [`sig`](OrgSignatureBuilder::sig)
    /// - [`ts`](OrgSignatureBuilder::ts)
    pub fn build(self) -> Result<OrgSignature, BuildError> {
        Ok(OrgSignature {
            key_id: self
                .key_id
                .ok_or_else(|| BuildError::missing_field("key_id"))?,
            sig: self.sig.ok_or_else(|| BuildError::missing_field("sig"))?,
            ts: self.ts.ok_or_else(|| BuildError::missing_field("ts"))?,
        })
    }
}
