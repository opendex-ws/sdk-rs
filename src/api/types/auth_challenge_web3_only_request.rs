pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AuthChallengeWeb3OnlyRequest {
    /// Must be `web3` to select wallet-signature challenge authentication. Partner JWT sign-in uses `AuthSigninRequest` instead.
    pub method: AuthChallengeMethod,
    /// Wallet details for the Web3 challenge. Provide a valid `address`, a `chain` of `SOL` or `RH`, and a matching `signatureProtocol`: `evm_personal_sign` for `RH`, or `solana_legacy` or `solana_siws` for `SOL`. `chainId` may be omitted; it defaults to the selected chain's ID (`900` for SOL or `4663` for RH). If provided, it must match the selected chain or the request is rejected. `domain` may be omitted. A non-empty request `Origin` takes precedence, followed by the supplied `domain`, then `Host`; the request is rejected if no domain is available.
    pub web3: AuthChallengeWeb3Request,
}

impl AuthChallengeWeb3OnlyRequest {
    pub fn builder() -> AuthChallengeWeb3OnlyRequestBuilder {
        <AuthChallengeWeb3OnlyRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuthChallengeWeb3OnlyRequestBuilder {
    method: Option<AuthChallengeMethod>,
    web3: Option<AuthChallengeWeb3Request>,
}

impl AuthChallengeWeb3OnlyRequestBuilder {
    pub fn method(mut self, value: AuthChallengeMethod) -> Self {
        self.method = Some(value);
        self
    }

    pub fn web3(mut self, value: AuthChallengeWeb3Request) -> Self {
        self.web3 = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AuthChallengeWeb3OnlyRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`method`](AuthChallengeWeb3OnlyRequestBuilder::method)
    /// - [`web3`](AuthChallengeWeb3OnlyRequestBuilder::web3)
    pub fn build(self) -> Result<AuthChallengeWeb3OnlyRequest, BuildError> {
        Ok(AuthChallengeWeb3OnlyRequest {
            method: self
                .method
                .ok_or_else(|| BuildError::missing_field("method"))?,
            web3: self.web3.ok_or_else(|| BuildError::missing_field("web3"))?,
        })
    }
}
