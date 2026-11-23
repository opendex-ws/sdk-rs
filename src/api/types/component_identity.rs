pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ComponentIdentity {
    pub address: Address,
    #[serde(rename = "codeHash")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_hash: Option<String>,
    /// Fingerprint of relevant configuration, dependencies and admin/upgrade controls.
    /// Verification must cover these inputs as well as the resolved implementation.
    #[serde(rename = "configHash")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implementation: Option<Address>,
    #[serde(rename = "implementationCodeHash")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implementation_code_hash: Option<String>,
}

impl ComponentIdentity {
    pub fn builder() -> ComponentIdentityBuilder {
        <ComponentIdentityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ComponentIdentityBuilder {
    address: Option<Address>,
    code_hash: Option<String>,
    config_hash: Option<String>,
    implementation: Option<Address>,
    implementation_code_hash: Option<String>,
}

impl ComponentIdentityBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn code_hash(mut self, value: impl Into<String>) -> Self {
        self.code_hash = Some(value.into());
        self
    }

    pub fn config_hash(mut self, value: impl Into<String>) -> Self {
        self.config_hash = Some(value.into());
        self
    }

    pub fn implementation(mut self, value: Address) -> Self {
        self.implementation = Some(value);
        self
    }

    pub fn implementation_code_hash(mut self, value: impl Into<String>) -> Self {
        self.implementation_code_hash = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ComponentIdentity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](ComponentIdentityBuilder::address)
    pub fn build(self) -> Result<ComponentIdentity, BuildError> {
        Ok(ComponentIdentity {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            code_hash: self.code_hash,
            config_hash: self.config_hash,
            implementation: self.implementation,
            implementation_code_hash: self.implementation_code_hash,
        })
    }
}
