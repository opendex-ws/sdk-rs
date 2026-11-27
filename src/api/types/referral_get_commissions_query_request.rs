pub use crate::prelude::*;

/// Query parameters for referral_get_commissions
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReferralGetCommissionsQueryRequest {
    /// Zero-based page index. Defaults to 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// Maximum commissions in the page. Defaults to 20 and is capped at 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl ReferralGetCommissionsQueryRequest {
    pub fn builder() -> ReferralGetCommissionsQueryRequestBuilder {
        <ReferralGetCommissionsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReferralGetCommissionsQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl ReferralGetCommissionsQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReferralGetCommissionsQueryRequest`].
    pub fn build(self) -> Result<ReferralGetCommissionsQueryRequest, BuildError> {
        Ok(ReferralGetCommissionsQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}

