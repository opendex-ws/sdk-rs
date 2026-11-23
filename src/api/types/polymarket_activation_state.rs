pub use crate::prelude::*;

/// Setup step of the deposit wallet. `ready` means orders can be placed.
/// `needs_onramp` means the wallet has no pUSD. `needs_approval` means
/// `POST /activation` must run. The other values report deployment problems
/// or a temporary limit; retry later.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PolymarketActivationState {
    Ready,
    NeedsOnramp,
    NeedsApproval,
    NotDeployed,
    Unavailable,
    UnsupportedWalletSetup,
    DeploymentAddressMismatch,
    DeploymentRejected,
    DeploymentFailed,
    DeploymentRecovery,
    DeploymentBudgetWait,
    SubmissionUnknown,
    QuotaWait,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PolymarketActivationState {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Ready => serializer.serialize_str("ready"),
            Self::NeedsOnramp => serializer.serialize_str("needs_onramp"),
            Self::NeedsApproval => serializer.serialize_str("needs_approval"),
            Self::NotDeployed => serializer.serialize_str("not_deployed"),
            Self::Unavailable => serializer.serialize_str("unavailable"),
            Self::UnsupportedWalletSetup => serializer.serialize_str("unsupported_wallet_setup"),
            Self::DeploymentAddressMismatch => {
                serializer.serialize_str("deployment_address_mismatch")
            }
            Self::DeploymentRejected => serializer.serialize_str("deployment_rejected"),
            Self::DeploymentFailed => serializer.serialize_str("deployment_failed"),
            Self::DeploymentRecovery => serializer.serialize_str("deployment_recovery"),
            Self::DeploymentBudgetWait => serializer.serialize_str("deployment_budget_wait"),
            Self::SubmissionUnknown => serializer.serialize_str("submission_unknown"),
            Self::QuotaWait => serializer.serialize_str("quota_wait"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PolymarketActivationState {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "ready" => Ok(Self::Ready),
            "needs_onramp" => Ok(Self::NeedsOnramp),
            "needs_approval" => Ok(Self::NeedsApproval),
            "not_deployed" => Ok(Self::NotDeployed),
            "unavailable" => Ok(Self::Unavailable),
            "unsupported_wallet_setup" => Ok(Self::UnsupportedWalletSetup),
            "deployment_address_mismatch" => Ok(Self::DeploymentAddressMismatch),
            "deployment_rejected" => Ok(Self::DeploymentRejected),
            "deployment_failed" => Ok(Self::DeploymentFailed),
            "deployment_recovery" => Ok(Self::DeploymentRecovery),
            "deployment_budget_wait" => Ok(Self::DeploymentBudgetWait),
            "submission_unknown" => Ok(Self::SubmissionUnknown),
            "quota_wait" => Ok(Self::QuotaWait),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PolymarketActivationState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ready => write!(f, "ready"),
            Self::NeedsOnramp => write!(f, "needs_onramp"),
            Self::NeedsApproval => write!(f, "needs_approval"),
            Self::NotDeployed => write!(f, "not_deployed"),
            Self::Unavailable => write!(f, "unavailable"),
            Self::UnsupportedWalletSetup => write!(f, "unsupported_wallet_setup"),
            Self::DeploymentAddressMismatch => write!(f, "deployment_address_mismatch"),
            Self::DeploymentRejected => write!(f, "deployment_rejected"),
            Self::DeploymentFailed => write!(f, "deployment_failed"),
            Self::DeploymentRecovery => write!(f, "deployment_recovery"),
            Self::DeploymentBudgetWait => write!(f, "deployment_budget_wait"),
            Self::SubmissionUnknown => write!(f, "submission_unknown"),
            Self::QuotaWait => write!(f, "quota_wait"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
