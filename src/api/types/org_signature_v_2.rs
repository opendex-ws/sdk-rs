pub use crate::prelude::*;

/// The v2 `org_signature` object the backend sends to the signer.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct OrgSignatureV2 {
    pub amount: String,
    pub id: String,
    #[serde(rename = "keyId")]
    pub key_id: String,
    #[serde(rename = "maxFeeUsdc")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_fee_usdc: Option<String>,
    pub mint: String,
    pub sig: String,
    pub to: String,
    pub ts: i64,
    pub version: i64,
}

impl OrgSignatureV2 {
    pub fn builder() -> OrgSignatureV2Builder {
        <OrgSignatureV2Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OrgSignatureV2Builder {
    amount: Option<String>,
    id: Option<String>,
    key_id: Option<String>,
    max_fee_usdc: Option<String>,
    mint: Option<String>,
    sig: Option<String>,
    to: Option<String>,
    ts: Option<i64>,
    version: Option<i64>,
}

impl OrgSignatureV2Builder {
    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn key_id(mut self, value: impl Into<String>) -> Self {
        self.key_id = Some(value.into());
        self
    }

    pub fn max_fee_usdc(mut self, value: impl Into<String>) -> Self {
        self.max_fee_usdc = Some(value.into());
        self
    }

    pub fn mint(mut self, value: impl Into<String>) -> Self {
        self.mint = Some(value.into());
        self
    }

    pub fn sig(mut self, value: impl Into<String>) -> Self {
        self.sig = Some(value.into());
        self
    }

    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    pub fn ts(mut self, value: i64) -> Self {
        self.ts = Some(value);
        self
    }

    pub fn version(mut self, value: i64) -> Self {
        self.version = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`OrgSignatureV2`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](OrgSignatureV2Builder::amount)
    /// - [`id`](OrgSignatureV2Builder::id)
    /// - [`key_id`](OrgSignatureV2Builder::key_id)
    /// - [`mint`](OrgSignatureV2Builder::mint)
    /// - [`sig`](OrgSignatureV2Builder::sig)
    /// - [`to`](OrgSignatureV2Builder::to)
    /// - [`ts`](OrgSignatureV2Builder::ts)
    /// - [`version`](OrgSignatureV2Builder::version)
    pub fn build(self) -> Result<OrgSignatureV2, BuildError> {
        Ok(OrgSignatureV2 {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            key_id: self
                .key_id
                .ok_or_else(|| BuildError::missing_field("key_id"))?,
            max_fee_usdc: self.max_fee_usdc,
            mint: self.mint.ok_or_else(|| BuildError::missing_field("mint"))?,
            sig: self.sig.ok_or_else(|| BuildError::missing_field("sig"))?,
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
            ts: self.ts.ok_or_else(|| BuildError::missing_field("ts"))?,
            version: self
                .version
                .ok_or_else(|| BuildError::missing_field("version"))?,
        })
    }
}
