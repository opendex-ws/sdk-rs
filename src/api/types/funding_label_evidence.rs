pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct FundingLabelEvidence {
    /// The address the label describes.
    pub address: String,
    /// How much to trust the label.
    pub confidence: String,
    /// What kind of entity the address is.
    #[serde(rename = "entityType")]
    pub entity_type: FundingLabelEvidenceEntityType,
    /// Known name for the address, such as an exchange.
    pub label: String,
    /// Who supplied the label.
    pub provider: String,
}

impl FundingLabelEvidence {
    pub fn builder() -> FundingLabelEvidenceBuilder {
        <FundingLabelEvidenceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FundingLabelEvidenceBuilder {
    address: Option<String>,
    confidence: Option<String>,
    entity_type: Option<FundingLabelEvidenceEntityType>,
    label: Option<String>,
    provider: Option<String>,
}

impl FundingLabelEvidenceBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn confidence(mut self, value: impl Into<String>) -> Self {
        self.confidence = Some(value.into());
        self
    }

    pub fn entity_type(mut self, value: FundingLabelEvidenceEntityType) -> Self {
        self.entity_type = Some(value);
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn provider(mut self, value: impl Into<String>) -> Self {
        self.provider = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`FundingLabelEvidence`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](FundingLabelEvidenceBuilder::address)
    /// - [`confidence`](FundingLabelEvidenceBuilder::confidence)
    /// - [`entity_type`](FundingLabelEvidenceBuilder::entity_type)
    /// - [`label`](FundingLabelEvidenceBuilder::label)
    /// - [`provider`](FundingLabelEvidenceBuilder::provider)
    pub fn build(self) -> Result<FundingLabelEvidence, BuildError> {
        Ok(FundingLabelEvidence {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            confidence: self
                .confidence
                .ok_or_else(|| BuildError::missing_field("confidence"))?,
            entity_type: self
                .entity_type
                .ok_or_else(|| BuildError::missing_field("entity_type"))?,
            label: self
                .label
                .ok_or_else(|| BuildError::missing_field("label"))?,
            provider: self
                .provider
                .ok_or_else(|| BuildError::missing_field("provider"))?,
        })
    }
}
