pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ScannerSocialsInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discord: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telegram: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub twitter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
}

impl ScannerSocialsInfo {
    pub fn builder() -> ScannerSocialsInfoBuilder {
        <ScannerSocialsInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerSocialsInfoBuilder {
    discord: Option<String>,
    telegram: Option<String>,
    twitter: Option<String>,
    website: Option<String>,
}

impl ScannerSocialsInfoBuilder {
    pub fn discord(mut self, value: impl Into<String>) -> Self {
        self.discord = Some(value.into());
        self
    }

    pub fn telegram(mut self, value: impl Into<String>) -> Self {
        self.telegram = Some(value.into());
        self
    }

    pub fn twitter(mut self, value: impl Into<String>) -> Self {
        self.twitter = Some(value.into());
        self
    }

    pub fn website(mut self, value: impl Into<String>) -> Self {
        self.website = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ScannerSocialsInfo`].
    pub fn build(self) -> Result<ScannerSocialsInfo, BuildError> {
        Ok(ScannerSocialsInfo {
            discord: self.discord,
            telegram: self.telegram,
            twitter: self.twitter,
            website: self.website,
        })
    }
}
