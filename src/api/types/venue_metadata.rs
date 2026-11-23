pub use crate::prelude::*;

/// Independent metadata for the selected physical pool. Nulls clear old facts.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct VenueMetadata {
    /// Independent catalog evidence for display, quote, simulation, and execution support. Each action still requires supported encoding, caller, data, limits, and successful full-route checks. UNKNOWN review alone does not prevent a supported action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capability: Option<VenueMetadataCapability>,
    /// Version of the canonical metadata projection for this pool. Apply newer correction snapshots and replace explicit `null` fields to clear retracted facts.
    #[serde(rename = "correctionVersion")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correction_version: Option<i64>,
    /// Physical protocol of the selected pool. This is independent of its current display venue and the token launch origin. A brand label does not select an execution codec or grant execution support.
    #[serde(rename = "executionProtocol")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub execution_protocol: Option<VenueMetadataExecutionProtocol>,
    /// Verified launch origin of the selected token. It can remain present when the token trades in a pool at another venue. Null means no canonical origin is available and clears a previous origin.
    #[serde(rename = "launchOrigin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launch_origin: Option<VenueMetadataLaunchOrigin>,
    /// Review of the selected pool and its components, separate from the token audit and execution capability. Missing observation or review remains UNKNOWN. A review of one pool does not apply to another pool for the same token.
    #[serde(rename = "poolAssessment")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool_assessment: Option<VenueMetadataPoolAssessment>,
}

impl VenueMetadata {
    pub fn builder() -> VenueMetadataBuilder {
        <VenueMetadataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VenueMetadataBuilder {
    capability: Option<VenueMetadataCapability>,
    correction_version: Option<i64>,
    execution_protocol: Option<VenueMetadataExecutionProtocol>,
    launch_origin: Option<VenueMetadataLaunchOrigin>,
    pool_assessment: Option<VenueMetadataPoolAssessment>,
}

impl VenueMetadataBuilder {
    pub fn capability(mut self, value: VenueMetadataCapability) -> Self {
        self.capability = Some(value);
        self
    }

    pub fn correction_version(mut self, value: i64) -> Self {
        self.correction_version = Some(value);
        self
    }

    pub fn execution_protocol(mut self, value: VenueMetadataExecutionProtocol) -> Self {
        self.execution_protocol = Some(value);
        self
    }

    pub fn launch_origin(mut self, value: VenueMetadataLaunchOrigin) -> Self {
        self.launch_origin = Some(value);
        self
    }

    pub fn pool_assessment(mut self, value: VenueMetadataPoolAssessment) -> Self {
        self.pool_assessment = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`VenueMetadata`].
    pub fn build(self) -> Result<VenueMetadata, BuildError> {
        Ok(VenueMetadata {
            capability: self.capability,
            correction_version: self.correction_version,
            execution_protocol: self.execution_protocol,
            launch_origin: self.launch_origin,
            pool_assessment: self.pool_assessment,
        })
    }
}
