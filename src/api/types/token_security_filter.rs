pub use crate::prelude::*;

/// Optional security criteria for scanner token filters. Omit a property or set it to `null` to leave that criterion unset.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenSecurityFilter {
    /// Set `true` to require a verified contract. `false` adds no constraint, and non-EVM tokens always pass.
    #[serde(rename = "contractVerified")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract_verified: Option<bool>,
    /// Set `false` to require a disabled or renounced freeze authority. `true` adds no constraint, and non-Solana tokens always pass.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub freezable: Option<bool>,
    /// Set `false` to exclude tokens that are honeypots or whose status is unknown. `true` is rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub honeypot: Option<bool>,
    /// Token-2022 transfer hook. `true` keeps only hooked tokens, `false`
    /// only tokens without a hook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hooked: Option<bool>,
    /// Set `true` to require some burned LP tokens.
    #[serde(rename = "lpBurned")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lp_burned: Option<bool>,
    /// Set `true` to require at least 90% of liquidity locked or burned. Bonding-curve pairs always pass, and a pair with no lock data never does.
    #[serde(rename = "lpLocked")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lp_locked: Option<bool>,
    /// Set `false` to require a disabled or renounced mint authority. `true` adds no constraint, and non-Solana tokens always pass.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mintable: Option<bool>,
    /// Select pool hook presence values NONE, PRESENT, or UNKNOWN. Missing pool observation matches UNKNOWN only. This does not filter token transfer hooks. Null, omitted, or empty lists do not restrict this dimension.
    #[serde(rename = "poolHookPresence")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool_hook_presence: Option<Vec<PoolHookPresence>>,
    /// Select pool review states UNKNOWN, REVIEWED, or UNSAFE. Missing or invalid review is UNKNOWN and cannot match REVIEWED. This filter does not grant execution support. Null, omitted, or empty lists do not restrict this dimension.
    #[serde(rename = "poolReviewStates")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool_review_states: Option<Vec<PoolReviewState>>,
    /// Set `false` to exclude proxy contracts. `true` is rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy: Option<bool>,
    /// Set `true` to require renounced contract ownership. `false` adds no constraint, and non-EVM tokens always pass.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renounced: Option<bool>,
    /// `true` keeps only tokens whose hook is UNKNOWN (not reviewed),
    /// `false` hides them.
    #[serde(rename = "unknownHook")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unknown_hook: Option<bool>,
    /// `true` keeps only tokens whose hook is UNSAFE (can block sells),
    /// `false` hides them.
    #[serde(rename = "unsafeHook")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unsafe_hook: Option<bool>,
}

impl TokenSecurityFilter {
    pub fn builder() -> TokenSecurityFilterBuilder {
        <TokenSecurityFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSecurityFilterBuilder {
    contract_verified: Option<bool>,
    freezable: Option<bool>,
    honeypot: Option<bool>,
    hooked: Option<bool>,
    lp_burned: Option<bool>,
    lp_locked: Option<bool>,
    mintable: Option<bool>,
    pool_hook_presence: Option<Vec<PoolHookPresence>>,
    pool_review_states: Option<Vec<PoolReviewState>>,
    proxy: Option<bool>,
    renounced: Option<bool>,
    unknown_hook: Option<bool>,
    unsafe_hook: Option<bool>,
}

impl TokenSecurityFilterBuilder {
    pub fn contract_verified(mut self, value: bool) -> Self {
        self.contract_verified = Some(value);
        self
    }

    pub fn freezable(mut self, value: bool) -> Self {
        self.freezable = Some(value);
        self
    }

    pub fn honeypot(mut self, value: bool) -> Self {
        self.honeypot = Some(value);
        self
    }

    pub fn hooked(mut self, value: bool) -> Self {
        self.hooked = Some(value);
        self
    }

    pub fn lp_burned(mut self, value: bool) -> Self {
        self.lp_burned = Some(value);
        self
    }

    pub fn lp_locked(mut self, value: bool) -> Self {
        self.lp_locked = Some(value);
        self
    }

    pub fn mintable(mut self, value: bool) -> Self {
        self.mintable = Some(value);
        self
    }

    pub fn pool_hook_presence(mut self, value: Vec<PoolHookPresence>) -> Self {
        self.pool_hook_presence = Some(value);
        self
    }

    pub fn pool_review_states(mut self, value: Vec<PoolReviewState>) -> Self {
        self.pool_review_states = Some(value);
        self
    }

    pub fn proxy(mut self, value: bool) -> Self {
        self.proxy = Some(value);
        self
    }

    pub fn renounced(mut self, value: bool) -> Self {
        self.renounced = Some(value);
        self
    }

    pub fn unknown_hook(mut self, value: bool) -> Self {
        self.unknown_hook = Some(value);
        self
    }

    pub fn unsafe_hook(mut self, value: bool) -> Self {
        self.unsafe_hook = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenSecurityFilter`].
    pub fn build(self) -> Result<TokenSecurityFilter, BuildError> {
        Ok(TokenSecurityFilter {
            contract_verified: self.contract_verified,
            freezable: self.freezable,
            honeypot: self.honeypot,
            hooked: self.hooked,
            lp_burned: self.lp_burned,
            lp_locked: self.lp_locked,
            mintable: self.mintable,
            pool_hook_presence: self.pool_hook_presence,
            pool_review_states: self.pool_review_states,
            proxy: self.proxy,
            renounced: self.renounced,
            unknown_hook: self.unknown_hook,
            unsafe_hook: self.unsafe_hook,
        })
    }
}
