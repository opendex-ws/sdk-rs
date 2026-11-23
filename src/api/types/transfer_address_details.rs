pub use crate::prelude::*;

/// One party on a confirmed deposit or withdraw.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TransferAddressDetails {
    /// On-chain address of this transfer party.
    pub address: String,
    /// Whether this party is a platform-managed slot wallet or an external address.
    #[serde(rename = "entityType")]
    pub entity_type: TransferAddressDetailsEntityType,
    /// Owner wallet of a platform-managed slot. Omitted when `entityType` is `external`.
    #[serde(rename = "ownerAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_address: Option<String>,
}

impl TransferAddressDetails {
    pub fn builder() -> TransferAddressDetailsBuilder {
        <TransferAddressDetailsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TransferAddressDetailsBuilder {
    address: Option<String>,
    entity_type: Option<TransferAddressDetailsEntityType>,
    owner_address: Option<String>,
}

impl TransferAddressDetailsBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn entity_type(mut self, value: TransferAddressDetailsEntityType) -> Self {
        self.entity_type = Some(value);
        self
    }

    pub fn owner_address(mut self, value: impl Into<String>) -> Self {
        self.owner_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TransferAddressDetails`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](TransferAddressDetailsBuilder::address)
    /// - [`entity_type`](TransferAddressDetailsBuilder::entity_type)
    pub fn build(self) -> Result<TransferAddressDetails, BuildError> {
        Ok(TransferAddressDetails {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            entity_type: self
                .entity_type
                .ok_or_else(|| BuildError::missing_field("entity_type"))?,
            owner_address: self.owner_address,
        })
    }
}
