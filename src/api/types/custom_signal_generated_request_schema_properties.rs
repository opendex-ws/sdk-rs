pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalGeneratedRequestSchemaProperties {
    #[serde(rename = "tokenAddress")]
    pub token_address: CustomSignalGeneratedAddressSchema,
    #[serde(rename = "pairAddress")]
    pub pair_address: CustomSignalGeneratedAddressSchema,
    pub chain: CustomSignalGeneratedChainSchema,
    #[serde(rename = "callerName")]
    pub caller_name: CustomSignalGeneratedCallerNameSchema,
    #[serde(rename = "callerAvatar")]
    pub caller_avatar: CustomSignalGeneratedAvatarSchema,
}

impl CustomSignalGeneratedRequestSchemaProperties {
    pub fn builder() -> CustomSignalGeneratedRequestSchemaPropertiesBuilder {
        <CustomSignalGeneratedRequestSchemaPropertiesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalGeneratedRequestSchemaPropertiesBuilder {
    token_address: Option<CustomSignalGeneratedAddressSchema>,
    pair_address: Option<CustomSignalGeneratedAddressSchema>,
    chain: Option<CustomSignalGeneratedChainSchema>,
    caller_name: Option<CustomSignalGeneratedCallerNameSchema>,
    caller_avatar: Option<CustomSignalGeneratedAvatarSchema>,
}

impl CustomSignalGeneratedRequestSchemaPropertiesBuilder {
    pub fn token_address(mut self, value: CustomSignalGeneratedAddressSchema) -> Self {
        self.token_address = Some(value);
        self
    }

    pub fn pair_address(mut self, value: CustomSignalGeneratedAddressSchema) -> Self {
        self.pair_address = Some(value);
        self
    }

    pub fn chain(mut self, value: CustomSignalGeneratedChainSchema) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn caller_name(mut self, value: CustomSignalGeneratedCallerNameSchema) -> Self {
        self.caller_name = Some(value);
        self
    }

    pub fn caller_avatar(mut self, value: CustomSignalGeneratedAvatarSchema) -> Self {
        self.caller_avatar = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalGeneratedRequestSchemaProperties`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_address`](CustomSignalGeneratedRequestSchemaPropertiesBuilder::token_address)
    /// - [`pair_address`](CustomSignalGeneratedRequestSchemaPropertiesBuilder::pair_address)
    /// - [`chain`](CustomSignalGeneratedRequestSchemaPropertiesBuilder::chain)
    /// - [`caller_name`](CustomSignalGeneratedRequestSchemaPropertiesBuilder::caller_name)
    /// - [`caller_avatar`](CustomSignalGeneratedRequestSchemaPropertiesBuilder::caller_avatar)
    pub fn build(self) -> Result<CustomSignalGeneratedRequestSchemaProperties, BuildError> {
        Ok(CustomSignalGeneratedRequestSchemaProperties {
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            caller_name: self
                .caller_name
                .ok_or_else(|| BuildError::missing_field("caller_name"))?,
            caller_avatar: self
                .caller_avatar
                .ok_or_else(|| BuildError::missing_field("caller_avatar"))?,
        })
    }
}
