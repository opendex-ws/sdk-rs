pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum CreateBotRequestSource {
        #[serde(rename = "INTEGRATION")]
        #[non_exhaustive]
        Integration {
            #[serde(rename = "callerId")]
            #[serde(skip_serializing_if = "Option::is_none")]
            caller_id: Option<String>,
            #[serde(rename = "integrationId")]
            integration_id: String,
            #[serde(rename = "metaFilter")]
            meta_filter: Vec<CustomMetaPredicate>,
        },

        #[serde(rename = "CALLER")]
        #[non_exhaustive]
        Caller {
            id: String,
        },

        #[serde(rename = "TG")]
        #[non_exhaustive]
        Tg {
            id: String,
        },

        #[serde(rename = "LIST")]
        #[non_exhaustive]
        List {
            id: String,
        },

        #[serde(rename = "WALLET")]
        #[non_exhaustive]
        Wallet {
            id: String,
        },

        #[serde(rename = "THESIS")]
        #[non_exhaustive]
        Thesis {
            id: String,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl CreateBotRequestSource {
    pub fn integration(integration_id: String, meta_filter: Vec<CustomMetaPredicate>) -> Self {
        Self::Integration { caller_id: None, integration_id, meta_filter }
    }

    pub fn caller(id: String) -> Self {
        Self::Caller { id }
    }

    pub fn tg(id: String) -> Self {
        Self::Tg { id }
    }

    pub fn list(id: String) -> Self {
        Self::List { id }
    }

    pub fn wallet(id: String) -> Self {
        Self::Wallet { id }
    }

    pub fn thesis(id: String) -> Self {
        Self::Thesis { id }
    }

    pub fn integration_with_caller_id(caller_id: String, integration_id: String, meta_filter: Vec<CustomMetaPredicate>) -> Self {
        Self::Integration { caller_id: Some(caller_id), integration_id, meta_filter }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
