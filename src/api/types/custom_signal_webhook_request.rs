pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalWebhookRequest {
    /// Token address on the selected chain. The server resolves a usable tracked pair.
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
    /// Chain name enabled in the server configuration. The published integration schema lists the chain names configured at publication.
    pub chain: Chain,
    /// Caller name within this integration. Trimmed and NFC-normalized, with 1 to 256 Unicode scalar values after normalization. U+0000 is rejected. Identity is case-sensitive; a new name creates a caller.
    #[serde(rename = "callerName")]
    pub caller_name: String,
    /// Optional pair address. Omit it or set it to `null` to let the server resolve the tracked pair.
    #[serde(rename = "pairAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pair_address: Option<String>,
    /// Omit to preserve the avatar or send `null` to clear it. To replace it, send Base64 image data, optionally with a data-URL prefix. JPEG, PNG, WebP, and GIF are supported, with maximum dimensions of 256 by 256 pixels. The complete request must fit within 1 MiB. Invalid image data or an upload failure preserves the avatar and adds callerAvatarUpdateFailed to the accepted-call warnings.
    #[serde(rename = "callerAvatar")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caller_avatar: Option<String>,
}

impl CustomSignalWebhookRequest {
    pub fn builder() -> CustomSignalWebhookRequestBuilder {
        <CustomSignalWebhookRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalWebhookRequestBuilder {
    token_address: Option<String>,
    chain: Option<Chain>,
    caller_name: Option<String>,
    pair_address: Option<String>,
    caller_avatar: Option<String>,
}

impl CustomSignalWebhookRequestBuilder {
    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn caller_name(mut self, value: impl Into<String>) -> Self {
        self.caller_name = Some(value.into());
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    pub fn caller_avatar(mut self, value: impl Into<String>) -> Self {
        self.caller_avatar = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalWebhookRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_address`](CustomSignalWebhookRequestBuilder::token_address)
    /// - [`chain`](CustomSignalWebhookRequestBuilder::chain)
    /// - [`caller_name`](CustomSignalWebhookRequestBuilder::caller_name)
    pub fn build(self) -> Result<CustomSignalWebhookRequest, BuildError> {
        Ok(CustomSignalWebhookRequest {
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            caller_name: self
                .caller_name
                .ok_or_else(|| BuildError::missing_field("caller_name"))?,
            pair_address: self.pair_address,
            caller_avatar: self.caller_avatar,
        })
    }
}
