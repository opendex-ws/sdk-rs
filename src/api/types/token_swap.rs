pub use crate::prelude::*;

/// A token swap record containing swap, transaction, and fee details, participating wallet and pair addresses, the trading platform, an outlier flag, and an optional bot-program identifier.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenSwap {
    #[serde(flatten)]
    pub token_swap_record_fields: TokenSwapRecord,
    /// Bot program behind the swap, when one is known.
    #[serde(rename = "botProgram")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot_program: Option<String>,
    /// Independent catalog evidence for display, quote, simulation, and execution support. Each action still requires supported encoding, caller, data, limits, and successful full-route checks. UNKNOWN review alone does not prevent a supported action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capability: Option<TokenSwapCapability>,
    /// Version of the canonical metadata projection for this pool. Apply newer correction snapshots and replace explicit `null` fields to clear retracted facts.
    #[serde(rename = "correctionVersion")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correction_version: Option<i64>,
    /// Classified program that routed or initiated the swap.
    #[serde(rename = "executionProgram")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub execution_program: Option<SwapExecutionProgram>,
    /// Physical protocol of the selected pool. This is independent of its current display venue and the token launch origin. A brand label does not select an execution codec or grant execution support.
    #[serde(rename = "executionProtocol")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub execution_protocol: Option<TokenSwapExecutionProtocol>,
    /// Unique identifier for the swap record.
    pub id: String,
    /// True when the indexer identified builder/Jito activity for the transaction.
    #[serde(rename = "isBuilder")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_builder: Option<bool>,
    /// True when this swap's wallet is the token's dev/creator.
    #[serde(rename = "isDev")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_dev: Option<bool>,
    /// Whether the swap is flagged as an outlier.
    #[serde(rename = "isOutlier")]
    pub is_outlier: bool,
    /// Human labels on the swap's wallet (empty when unlabeled).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<WalletLabelInfo>>,
    /// Verified launch origin of the selected token. It can remain present when the token trades in a pool at another venue. Null means no canonical origin is available and clears a previous origin.
    #[serde(rename = "launchOrigin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launch_origin: Option<TokenSwapLaunchOrigin>,
    /// Address of the pair the swap happened on. After a migration this is the pair migrated to.
    #[serde(rename = "pairAddress")]
    pub pair_address: String,
    /// Platform the swap happened on.
    #[serde(rename = "platformType")]
    pub platform_type: TokenSwapPlatformType,
    /// Review of the selected pool and its components, separate from the token audit and execution capability. Missing observation or review remains UNKNOWN. A review of one pool does not apply to another pool for the same token.
    #[serde(rename = "poolAssessment")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool_assessment: Option<TokenSwapPoolAssessment>,
    /// Position of the transaction within its block, when observed by the indexer.
    #[serde(rename = "txPlacePercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tx_place_percent: Option<i64>,
    /// Address of the wallet that made the swap.
    #[serde(rename = "walletAddress")]
    pub wallet_address: Address,
}

impl TokenSwap {
    pub fn builder() -> TokenSwapBuilder {
        <TokenSwapBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSwapBuilder {
    token_swap_record_fields: Option<TokenSwapRecord>,
    bot_program: Option<String>,
    capability: Option<TokenSwapCapability>,
    correction_version: Option<i64>,
    execution_program: Option<SwapExecutionProgram>,
    execution_protocol: Option<TokenSwapExecutionProtocol>,
    id: Option<String>,
    is_builder: Option<bool>,
    is_dev: Option<bool>,
    is_outlier: Option<bool>,
    labels: Option<Vec<WalletLabelInfo>>,
    launch_origin: Option<TokenSwapLaunchOrigin>,
    pair_address: Option<String>,
    platform_type: Option<TokenSwapPlatformType>,
    pool_assessment: Option<TokenSwapPoolAssessment>,
    tx_place_percent: Option<i64>,
    wallet_address: Option<Address>,
}

impl TokenSwapBuilder {
    pub fn token_swap_record_fields(mut self, value: TokenSwapRecord) -> Self {
        self.token_swap_record_fields = Some(value);
        self
    }

    pub fn bot_program(mut self, value: impl Into<String>) -> Self {
        self.bot_program = Some(value.into());
        self
    }

    pub fn capability(mut self, value: TokenSwapCapability) -> Self {
        self.capability = Some(value);
        self
    }

    pub fn correction_version(mut self, value: i64) -> Self {
        self.correction_version = Some(value);
        self
    }

    pub fn execution_program(mut self, value: SwapExecutionProgram) -> Self {
        self.execution_program = Some(value);
        self
    }

    pub fn execution_protocol(mut self, value: TokenSwapExecutionProtocol) -> Self {
        self.execution_protocol = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn is_builder(mut self, value: bool) -> Self {
        self.is_builder = Some(value);
        self
    }

    pub fn is_dev(mut self, value: bool) -> Self {
        self.is_dev = Some(value);
        self
    }

    pub fn is_outlier(mut self, value: bool) -> Self {
        self.is_outlier = Some(value);
        self
    }

    pub fn labels(mut self, value: Vec<WalletLabelInfo>) -> Self {
        self.labels = Some(value);
        self
    }

    pub fn launch_origin(mut self, value: TokenSwapLaunchOrigin) -> Self {
        self.launch_origin = Some(value);
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    pub fn platform_type(mut self, value: TokenSwapPlatformType) -> Self {
        self.platform_type = Some(value);
        self
    }

    pub fn pool_assessment(mut self, value: TokenSwapPoolAssessment) -> Self {
        self.pool_assessment = Some(value);
        self
    }

    pub fn tx_place_percent(mut self, value: i64) -> Self {
        self.tx_place_percent = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenSwap`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_swap_record_fields`](TokenSwapBuilder::token_swap_record_fields)
    /// - [`id`](TokenSwapBuilder::id)
    /// - [`is_outlier`](TokenSwapBuilder::is_outlier)
    /// - [`pair_address`](TokenSwapBuilder::pair_address)
    /// - [`platform_type`](TokenSwapBuilder::platform_type)
    /// - [`wallet_address`](TokenSwapBuilder::wallet_address)
    pub fn build(self) -> Result<TokenSwap, BuildError> {
        Ok(TokenSwap {
            token_swap_record_fields: self
                .token_swap_record_fields
                .ok_or_else(|| BuildError::missing_field("token_swap_record_fields"))?,
            bot_program: self.bot_program,
            capability: self.capability,
            correction_version: self.correction_version,
            execution_program: self.execution_program,
            execution_protocol: self.execution_protocol,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            is_builder: self.is_builder,
            is_dev: self.is_dev,
            is_outlier: self
                .is_outlier
                .ok_or_else(|| BuildError::missing_field("is_outlier"))?,
            labels: self.labels,
            launch_origin: self.launch_origin,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            platform_type: self
                .platform_type
                .ok_or_else(|| BuildError::missing_field("platform_type"))?,
            pool_assessment: self.pool_assessment,
            tx_place_percent: self.tx_place_percent,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
