pub use crate::prelude::*;

/// Query parameters for scanner_trenches
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScannerTrenchesQueryRequest {
    /// Bonding-curve lifecycle phase (required)
    pub phase: TrenchesPhase,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(rename = "rankBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank_by: Option<RankBy>,
    #[serde(rename = "orderBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<OrderBy>,
    #[serde(rename = "timeFrame")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_frame: Option<TimeFrame>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<SupportedChainName>,
    #[serde(default)]
    pub platforms: Vec<Option<DexFilter>>,
    #[serde(rename = "dexPaid")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dex_paid: Option<bool>,
    #[serde(rename = "freezeAuthorityDisabled")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub freeze_authority_disabled: Option<bool>,
    #[serde(rename = "mintAuthorityDisabled")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mint_authority_disabled: Option<bool>,
    #[serde(rename = "isRenounced")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_renounced: Option<bool>,
    #[serde(rename = "isVerified")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_verified: Option<bool>,
    #[serde(rename = "lpLocked")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lp_locked: Option<bool>,
    #[serde(rename = "notHoneypot")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_honeypot: Option<bool>,
    #[serde(rename = "notProxy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_proxy: Option<bool>,
    #[serde(rename = "hideBondingCurve")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_bonding_curve: Option<bool>,
    #[serde(rename = "hideBondingCurveGraduated")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_bonding_curve_graduated: Option<bool>,
    #[serde(rename = "maxDevWalletPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_dev_wallet_percent: Option<f64>,
    #[serde(rename = "maxWalletPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_wallet_percent: Option<f64>,
    #[serde(rename = "maxTxPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_tx_percent: Option<f64>,
    #[serde(rename = "minMarketCap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_market_cap: Option<f64>,
    #[serde(rename = "maxMarketCap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_market_cap: Option<f64>,
    #[serde(rename = "minLiquidity")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_liquidity: Option<f64>,
    #[serde(rename = "maxLiquidity")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_liquidity: Option<f64>,
    #[serde(rename = "minAgeHours")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_age_hours: Option<f64>,
    #[serde(rename = "maxAgeHours")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_age_hours: Option<f64>,
    #[serde(rename = "maxBuyTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_buy_tax: Option<f64>,
    #[serde(rename = "maxSellTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_sell_tax: Option<f64>,
    #[serde(rename = "maxTransferTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_transfer_tax: Option<f64>,
    #[serde(rename = "minBuys5m")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_buys5m: Option<i64>,
    #[serde(rename = "maxBuys5m")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_buys5m: Option<i64>,
    #[serde(rename = "minBuys1h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_buys1h: Option<i64>,
    #[serde(rename = "maxBuys1h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_buys1h: Option<i64>,
    #[serde(rename = "minBuys6h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_buys6h: Option<i64>,
    #[serde(rename = "maxBuys6h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_buys6h: Option<i64>,
    #[serde(rename = "minBuys24h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_buys24h: Option<i64>,
    #[serde(rename = "maxBuys24h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_buys24h: Option<i64>,
    #[serde(rename = "minSells5m")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_sells5m: Option<i64>,
    #[serde(rename = "maxSells5m")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_sells5m: Option<i64>,
    #[serde(rename = "minSells1h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_sells1h: Option<i64>,
    #[serde(rename = "maxSells1h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_sells1h: Option<i64>,
    #[serde(rename = "minSells6h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_sells6h: Option<i64>,
    #[serde(rename = "maxSells6h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_sells6h: Option<i64>,
    #[serde(rename = "minSells24h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_sells24h: Option<i64>,
    #[serde(rename = "maxSells24h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_sells24h: Option<i64>,
    #[serde(rename = "minTxns5m")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_txns5m: Option<i64>,
    #[serde(rename = "maxTxns5m")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_txns5m: Option<i64>,
    #[serde(rename = "minTxns1h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_txns1h: Option<i64>,
    #[serde(rename = "maxTxns1h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_txns1h: Option<i64>,
    #[serde(rename = "minTxns6h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_txns6h: Option<i64>,
    #[serde(rename = "maxTxns6h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_txns6h: Option<i64>,
    #[serde(rename = "minTxns24h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_txns24h: Option<i64>,
    #[serde(rename = "maxTxns24h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_txns24h: Option<i64>,
    #[serde(rename = "minVolume5m")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_volume5m: Option<f64>,
    #[serde(rename = "maxVolume5m")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_volume5m: Option<f64>,
    #[serde(rename = "minVolume1h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_volume1h: Option<f64>,
    #[serde(rename = "maxVolume1h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_volume1h: Option<f64>,
    #[serde(rename = "minVolume6h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_volume6h: Option<f64>,
    #[serde(rename = "maxVolume6h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_volume6h: Option<f64>,
    #[serde(rename = "minVolume24h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_volume24h: Option<f64>,
    #[serde(rename = "maxVolume24h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_volume24h: Option<f64>,
    #[serde(rename = "minPriceChange5m")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_price_change5m: Option<f64>,
    #[serde(rename = "maxPriceChange5m")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_price_change5m: Option<f64>,
    #[serde(rename = "minPriceChange1h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_price_change1h: Option<f64>,
    #[serde(rename = "maxPriceChange1h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_price_change1h: Option<f64>,
    #[serde(rename = "minPriceChange6h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_price_change6h: Option<f64>,
    #[serde(rename = "maxPriceChange6h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_price_change6h: Option<f64>,
    #[serde(rename = "minPriceChange24h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_price_change24h: Option<f64>,
    #[serde(rename = "maxPriceChange24h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_price_change24h: Option<f64>,
    #[serde(rename = "hasWebsite")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_website: Option<bool>,
    #[serde(rename = "hasTwitter")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_twitter: Option<bool>,
    #[serde(rename = "hasTelegram")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_telegram: Option<bool>,
    #[serde(rename = "hasDiscord")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_discord: Option<bool>,
    #[serde(rename = "hasAnySocial")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_any_social: Option<bool>,
    #[serde(rename = "minSnipers")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_snipers: Option<i64>,
    #[serde(rename = "maxSnipers")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_snipers: Option<i64>,
    #[serde(rename = "minBundlers")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_bundlers: Option<i64>,
    #[serde(rename = "maxBundlers")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_bundlers: Option<i64>,
    #[serde(rename = "minInsiders")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_insiders: Option<i64>,
    #[serde(rename = "maxInsiders")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_insiders: Option<i64>,
    #[serde(rename = "minTraders")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_traders: Option<i64>,
    #[serde(rename = "maxTraders")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_traders: Option<i64>,
    /// Minimum percentage of total supply held by snipers (0.00–100.00).
    #[serde(rename = "minSniperHoldingPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_sniper_holding_pct: Option<f64>,
    /// Maximum percentage of total supply held by snipers (0.00–100.00).
    #[serde(rename = "maxSniperHoldingPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_sniper_holding_pct: Option<f64>,
    /// Minimum percentage of total supply held by bundlers (0.00–100.00).
    #[serde(rename = "minBundlerHoldingPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_bundler_holding_pct: Option<f64>,
    /// Maximum percentage of total supply held by bundlers (0.00–100.00).
    #[serde(rename = "maxBundlerHoldingPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_bundler_holding_pct: Option<f64>,
    /// Minimum percentage of total supply held by insiders (0.00–100.00).
    #[serde(rename = "minInsiderHoldingPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_insider_holding_pct: Option<f64>,
    /// Maximum percentage of total supply held by insiders (0.00–100.00).
    #[serde(rename = "maxInsiderHoldingPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_insider_holding_pct: Option<f64>,
    /// Minimum percentage of total supply held by traders (0.00–100.00).
    #[serde(rename = "minTraderHoldingPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_trader_holding_pct: Option<f64>,
    /// Maximum percentage of total supply held by traders (0.00–100.00).
    #[serde(rename = "maxTraderHoldingPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_trader_holding_pct: Option<f64>,
    /// Minimum percentage of total supply held by the dev wallet (0.00–100.00).
    #[serde(rename = "minDevHoldingPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_dev_holding_pct: Option<f64>,
    /// Maximum percentage of total supply held by the dev wallet (0.00–100.00).
    #[serde(rename = "maxDevHoldingPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_dev_holding_pct: Option<f64>,
    /// Minimum percentage of total supply held by top 10 wallets (0.00–100.00).
    #[serde(rename = "minTop10HoldingPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_top10holding_pct: Option<f64>,
    /// Maximum percentage of total supply held by top 10 wallets (0.00–100.00).
    #[serde(rename = "maxTop10HoldingPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_top10holding_pct: Option<f64>,
    #[serde(default)]
    pub callers: Vec<Option<String>>,
    #[serde(default)]
    pub algos: Vec<Option<String>>,
    #[serde(rename = "telegramConnections")]
    #[serde(default)]
    pub telegram_connections: Vec<Option<String>>,
    #[serde(rename = "telegramSenders")]
    #[serde(default)]
    pub telegram_senders: Vec<Option<i64>>,
    #[serde(default)]
    pub wallets: Vec<Option<String>>,
    #[serde(rename = "minCallCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_call_count: Option<i64>,
    #[serde(rename = "maxCallCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_call_count: Option<i64>,
}

impl ScannerTrenchesQueryRequest {
    pub fn builder() -> ScannerTrenchesQueryRequestBuilder {
        <ScannerTrenchesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerTrenchesQueryRequestBuilder {
    phase: Option<TrenchesPhase>,
    page: Option<i64>,
    rank_by: Option<RankBy>,
    order_by: Option<OrderBy>,
    time_frame: Option<TimeFrame>,
    chain: Option<SupportedChainName>,
    platforms: Option<Vec<Option<DexFilter>>>,
    dex_paid: Option<bool>,
    freeze_authority_disabled: Option<bool>,
    mint_authority_disabled: Option<bool>,
    is_renounced: Option<bool>,
    is_verified: Option<bool>,
    lp_locked: Option<bool>,
    not_honeypot: Option<bool>,
    not_proxy: Option<bool>,
    hide_bonding_curve: Option<bool>,
    hide_bonding_curve_graduated: Option<bool>,
    max_dev_wallet_percent: Option<f64>,
    max_wallet_percent: Option<f64>,
    max_tx_percent: Option<f64>,
    min_market_cap: Option<f64>,
    max_market_cap: Option<f64>,
    min_liquidity: Option<f64>,
    max_liquidity: Option<f64>,
    min_age_hours: Option<f64>,
    max_age_hours: Option<f64>,
    max_buy_tax: Option<f64>,
    max_sell_tax: Option<f64>,
    max_transfer_tax: Option<f64>,
    min_buys5m: Option<i64>,
    max_buys5m: Option<i64>,
    min_buys1h: Option<i64>,
    max_buys1h: Option<i64>,
    min_buys6h: Option<i64>,
    max_buys6h: Option<i64>,
    min_buys24h: Option<i64>,
    max_buys24h: Option<i64>,
    min_sells5m: Option<i64>,
    max_sells5m: Option<i64>,
    min_sells1h: Option<i64>,
    max_sells1h: Option<i64>,
    min_sells6h: Option<i64>,
    max_sells6h: Option<i64>,
    min_sells24h: Option<i64>,
    max_sells24h: Option<i64>,
    min_txns5m: Option<i64>,
    max_txns5m: Option<i64>,
    min_txns1h: Option<i64>,
    max_txns1h: Option<i64>,
    min_txns6h: Option<i64>,
    max_txns6h: Option<i64>,
    min_txns24h: Option<i64>,
    max_txns24h: Option<i64>,
    min_volume5m: Option<f64>,
    max_volume5m: Option<f64>,
    min_volume1h: Option<f64>,
    max_volume1h: Option<f64>,
    min_volume6h: Option<f64>,
    max_volume6h: Option<f64>,
    min_volume24h: Option<f64>,
    max_volume24h: Option<f64>,
    min_price_change5m: Option<f64>,
    max_price_change5m: Option<f64>,
    min_price_change1h: Option<f64>,
    max_price_change1h: Option<f64>,
    min_price_change6h: Option<f64>,
    max_price_change6h: Option<f64>,
    min_price_change24h: Option<f64>,
    max_price_change24h: Option<f64>,
    has_website: Option<bool>,
    has_twitter: Option<bool>,
    has_telegram: Option<bool>,
    has_discord: Option<bool>,
    has_any_social: Option<bool>,
    min_snipers: Option<i64>,
    max_snipers: Option<i64>,
    min_bundlers: Option<i64>,
    max_bundlers: Option<i64>,
    min_insiders: Option<i64>,
    max_insiders: Option<i64>,
    min_traders: Option<i64>,
    max_traders: Option<i64>,
    min_sniper_holding_pct: Option<f64>,
    max_sniper_holding_pct: Option<f64>,
    min_bundler_holding_pct: Option<f64>,
    max_bundler_holding_pct: Option<f64>,
    min_insider_holding_pct: Option<f64>,
    max_insider_holding_pct: Option<f64>,
    min_trader_holding_pct: Option<f64>,
    max_trader_holding_pct: Option<f64>,
    min_dev_holding_pct: Option<f64>,
    max_dev_holding_pct: Option<f64>,
    min_top10holding_pct: Option<f64>,
    max_top10holding_pct: Option<f64>,
    callers: Option<Vec<Option<String>>>,
    algos: Option<Vec<Option<String>>>,
    telegram_connections: Option<Vec<Option<String>>>,
    telegram_senders: Option<Vec<Option<i64>>>,
    wallets: Option<Vec<Option<String>>>,
    min_call_count: Option<i64>,
    max_call_count: Option<i64>,
}

impl ScannerTrenchesQueryRequestBuilder {
    pub fn phase(mut self, value: TrenchesPhase) -> Self {
        self.phase = Some(value);
        self
    }

    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn rank_by(mut self, value: RankBy) -> Self {
        self.rank_by = Some(value);
        self
    }

    pub fn order_by(mut self, value: OrderBy) -> Self {
        self.order_by = Some(value);
        self
    }

    pub fn time_frame(mut self, value: TimeFrame) -> Self {
        self.time_frame = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn platforms(mut self, value: Vec<Option<DexFilter>>) -> Self {
        self.platforms = Some(value);
        self
    }

    pub fn dex_paid(mut self, value: bool) -> Self {
        self.dex_paid = Some(value);
        self
    }

    pub fn freeze_authority_disabled(mut self, value: bool) -> Self {
        self.freeze_authority_disabled = Some(value);
        self
    }

    pub fn mint_authority_disabled(mut self, value: bool) -> Self {
        self.mint_authority_disabled = Some(value);
        self
    }

    pub fn is_renounced(mut self, value: bool) -> Self {
        self.is_renounced = Some(value);
        self
    }

    pub fn is_verified(mut self, value: bool) -> Self {
        self.is_verified = Some(value);
        self
    }

    pub fn lp_locked(mut self, value: bool) -> Self {
        self.lp_locked = Some(value);
        self
    }

    pub fn not_honeypot(mut self, value: bool) -> Self {
        self.not_honeypot = Some(value);
        self
    }

    pub fn not_proxy(mut self, value: bool) -> Self {
        self.not_proxy = Some(value);
        self
    }

    pub fn hide_bonding_curve(mut self, value: bool) -> Self {
        self.hide_bonding_curve = Some(value);
        self
    }

    pub fn hide_bonding_curve_graduated(mut self, value: bool) -> Self {
        self.hide_bonding_curve_graduated = Some(value);
        self
    }

    pub fn max_dev_wallet_percent(mut self, value: f64) -> Self {
        self.max_dev_wallet_percent = Some(value);
        self
    }

    pub fn max_wallet_percent(mut self, value: f64) -> Self {
        self.max_wallet_percent = Some(value);
        self
    }

    pub fn max_tx_percent(mut self, value: f64) -> Self {
        self.max_tx_percent = Some(value);
        self
    }

    pub fn min_market_cap(mut self, value: f64) -> Self {
        self.min_market_cap = Some(value);
        self
    }

    pub fn max_market_cap(mut self, value: f64) -> Self {
        self.max_market_cap = Some(value);
        self
    }

    pub fn min_liquidity(mut self, value: f64) -> Self {
        self.min_liquidity = Some(value);
        self
    }

    pub fn max_liquidity(mut self, value: f64) -> Self {
        self.max_liquidity = Some(value);
        self
    }

    pub fn min_age_hours(mut self, value: f64) -> Self {
        self.min_age_hours = Some(value);
        self
    }

    pub fn max_age_hours(mut self, value: f64) -> Self {
        self.max_age_hours = Some(value);
        self
    }

    pub fn max_buy_tax(mut self, value: f64) -> Self {
        self.max_buy_tax = Some(value);
        self
    }

    pub fn max_sell_tax(mut self, value: f64) -> Self {
        self.max_sell_tax = Some(value);
        self
    }

    pub fn max_transfer_tax(mut self, value: f64) -> Self {
        self.max_transfer_tax = Some(value);
        self
    }

    pub fn min_buys5m(mut self, value: i64) -> Self {
        self.min_buys5m = Some(value);
        self
    }

    pub fn max_buys5m(mut self, value: i64) -> Self {
        self.max_buys5m = Some(value);
        self
    }

    pub fn min_buys1h(mut self, value: i64) -> Self {
        self.min_buys1h = Some(value);
        self
    }

    pub fn max_buys1h(mut self, value: i64) -> Self {
        self.max_buys1h = Some(value);
        self
    }

    pub fn min_buys6h(mut self, value: i64) -> Self {
        self.min_buys6h = Some(value);
        self
    }

    pub fn max_buys6h(mut self, value: i64) -> Self {
        self.max_buys6h = Some(value);
        self
    }

    pub fn min_buys24h(mut self, value: i64) -> Self {
        self.min_buys24h = Some(value);
        self
    }

    pub fn max_buys24h(mut self, value: i64) -> Self {
        self.max_buys24h = Some(value);
        self
    }

    pub fn min_sells5m(mut self, value: i64) -> Self {
        self.min_sells5m = Some(value);
        self
    }

    pub fn max_sells5m(mut self, value: i64) -> Self {
        self.max_sells5m = Some(value);
        self
    }

    pub fn min_sells1h(mut self, value: i64) -> Self {
        self.min_sells1h = Some(value);
        self
    }

    pub fn max_sells1h(mut self, value: i64) -> Self {
        self.max_sells1h = Some(value);
        self
    }

    pub fn min_sells6h(mut self, value: i64) -> Self {
        self.min_sells6h = Some(value);
        self
    }

    pub fn max_sells6h(mut self, value: i64) -> Self {
        self.max_sells6h = Some(value);
        self
    }

    pub fn min_sells24h(mut self, value: i64) -> Self {
        self.min_sells24h = Some(value);
        self
    }

    pub fn max_sells24h(mut self, value: i64) -> Self {
        self.max_sells24h = Some(value);
        self
    }

    pub fn min_txns5m(mut self, value: i64) -> Self {
        self.min_txns5m = Some(value);
        self
    }

    pub fn max_txns5m(mut self, value: i64) -> Self {
        self.max_txns5m = Some(value);
        self
    }

    pub fn min_txns1h(mut self, value: i64) -> Self {
        self.min_txns1h = Some(value);
        self
    }

    pub fn max_txns1h(mut self, value: i64) -> Self {
        self.max_txns1h = Some(value);
        self
    }

    pub fn min_txns6h(mut self, value: i64) -> Self {
        self.min_txns6h = Some(value);
        self
    }

    pub fn max_txns6h(mut self, value: i64) -> Self {
        self.max_txns6h = Some(value);
        self
    }

    pub fn min_txns24h(mut self, value: i64) -> Self {
        self.min_txns24h = Some(value);
        self
    }

    pub fn max_txns24h(mut self, value: i64) -> Self {
        self.max_txns24h = Some(value);
        self
    }

    pub fn min_volume5m(mut self, value: f64) -> Self {
        self.min_volume5m = Some(value);
        self
    }

    pub fn max_volume5m(mut self, value: f64) -> Self {
        self.max_volume5m = Some(value);
        self
    }

    pub fn min_volume1h(mut self, value: f64) -> Self {
        self.min_volume1h = Some(value);
        self
    }

    pub fn max_volume1h(mut self, value: f64) -> Self {
        self.max_volume1h = Some(value);
        self
    }

    pub fn min_volume6h(mut self, value: f64) -> Self {
        self.min_volume6h = Some(value);
        self
    }

    pub fn max_volume6h(mut self, value: f64) -> Self {
        self.max_volume6h = Some(value);
        self
    }

    pub fn min_volume24h(mut self, value: f64) -> Self {
        self.min_volume24h = Some(value);
        self
    }

    pub fn max_volume24h(mut self, value: f64) -> Self {
        self.max_volume24h = Some(value);
        self
    }

    pub fn min_price_change5m(mut self, value: f64) -> Self {
        self.min_price_change5m = Some(value);
        self
    }

    pub fn max_price_change5m(mut self, value: f64) -> Self {
        self.max_price_change5m = Some(value);
        self
    }

    pub fn min_price_change1h(mut self, value: f64) -> Self {
        self.min_price_change1h = Some(value);
        self
    }

    pub fn max_price_change1h(mut self, value: f64) -> Self {
        self.max_price_change1h = Some(value);
        self
    }

    pub fn min_price_change6h(mut self, value: f64) -> Self {
        self.min_price_change6h = Some(value);
        self
    }

    pub fn max_price_change6h(mut self, value: f64) -> Self {
        self.max_price_change6h = Some(value);
        self
    }

    pub fn min_price_change24h(mut self, value: f64) -> Self {
        self.min_price_change24h = Some(value);
        self
    }

    pub fn max_price_change24h(mut self, value: f64) -> Self {
        self.max_price_change24h = Some(value);
        self
    }

    pub fn has_website(mut self, value: bool) -> Self {
        self.has_website = Some(value);
        self
    }

    pub fn has_twitter(mut self, value: bool) -> Self {
        self.has_twitter = Some(value);
        self
    }

    pub fn has_telegram(mut self, value: bool) -> Self {
        self.has_telegram = Some(value);
        self
    }

    pub fn has_discord(mut self, value: bool) -> Self {
        self.has_discord = Some(value);
        self
    }

    pub fn has_any_social(mut self, value: bool) -> Self {
        self.has_any_social = Some(value);
        self
    }

    pub fn min_snipers(mut self, value: i64) -> Self {
        self.min_snipers = Some(value);
        self
    }

    pub fn max_snipers(mut self, value: i64) -> Self {
        self.max_snipers = Some(value);
        self
    }

    pub fn min_bundlers(mut self, value: i64) -> Self {
        self.min_bundlers = Some(value);
        self
    }

    pub fn max_bundlers(mut self, value: i64) -> Self {
        self.max_bundlers = Some(value);
        self
    }

    pub fn min_insiders(mut self, value: i64) -> Self {
        self.min_insiders = Some(value);
        self
    }

    pub fn max_insiders(mut self, value: i64) -> Self {
        self.max_insiders = Some(value);
        self
    }

    pub fn min_traders(mut self, value: i64) -> Self {
        self.min_traders = Some(value);
        self
    }

    pub fn max_traders(mut self, value: i64) -> Self {
        self.max_traders = Some(value);
        self
    }

    pub fn min_sniper_holding_pct(mut self, value: f64) -> Self {
        self.min_sniper_holding_pct = Some(value);
        self
    }

    pub fn max_sniper_holding_pct(mut self, value: f64) -> Self {
        self.max_sniper_holding_pct = Some(value);
        self
    }

    pub fn min_bundler_holding_pct(mut self, value: f64) -> Self {
        self.min_bundler_holding_pct = Some(value);
        self
    }

    pub fn max_bundler_holding_pct(mut self, value: f64) -> Self {
        self.max_bundler_holding_pct = Some(value);
        self
    }

    pub fn min_insider_holding_pct(mut self, value: f64) -> Self {
        self.min_insider_holding_pct = Some(value);
        self
    }

    pub fn max_insider_holding_pct(mut self, value: f64) -> Self {
        self.max_insider_holding_pct = Some(value);
        self
    }

    pub fn min_trader_holding_pct(mut self, value: f64) -> Self {
        self.min_trader_holding_pct = Some(value);
        self
    }

    pub fn max_trader_holding_pct(mut self, value: f64) -> Self {
        self.max_trader_holding_pct = Some(value);
        self
    }

    pub fn min_dev_holding_pct(mut self, value: f64) -> Self {
        self.min_dev_holding_pct = Some(value);
        self
    }

    pub fn max_dev_holding_pct(mut self, value: f64) -> Self {
        self.max_dev_holding_pct = Some(value);
        self
    }

    pub fn min_top10holding_pct(mut self, value: f64) -> Self {
        self.min_top10holding_pct = Some(value);
        self
    }

    pub fn max_top10holding_pct(mut self, value: f64) -> Self {
        self.max_top10holding_pct = Some(value);
        self
    }

    pub fn callers(mut self, value: Vec<Option<String>>) -> Self {
        self.callers = Some(value);
        self
    }

    pub fn algos(mut self, value: Vec<Option<String>>) -> Self {
        self.algos = Some(value);
        self
    }

    pub fn telegram_connections(mut self, value: Vec<Option<String>>) -> Self {
        self.telegram_connections = Some(value);
        self
    }

    pub fn telegram_senders(mut self, value: Vec<Option<i64>>) -> Self {
        self.telegram_senders = Some(value);
        self
    }

    pub fn wallets(mut self, value: Vec<Option<String>>) -> Self {
        self.wallets = Some(value);
        self
    }

    pub fn min_call_count(mut self, value: i64) -> Self {
        self.min_call_count = Some(value);
        self
    }

    pub fn max_call_count(mut self, value: i64) -> Self {
        self.max_call_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerTrenchesQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`phase`](ScannerTrenchesQueryRequestBuilder::phase)
    /// - [`platforms`](ScannerTrenchesQueryRequestBuilder::platforms)
    /// - [`callers`](ScannerTrenchesQueryRequestBuilder::callers)
    /// - [`algos`](ScannerTrenchesQueryRequestBuilder::algos)
    /// - [`telegram_connections`](ScannerTrenchesQueryRequestBuilder::telegram_connections)
    /// - [`telegram_senders`](ScannerTrenchesQueryRequestBuilder::telegram_senders)
    /// - [`wallets`](ScannerTrenchesQueryRequestBuilder::wallets)
    pub fn build(self) -> Result<ScannerTrenchesQueryRequest, BuildError> {
        Ok(ScannerTrenchesQueryRequest {
            phase: self
                .phase
                .ok_or_else(|| BuildError::missing_field("phase"))?,
            page: self.page,
            rank_by: self.rank_by,
            order_by: self.order_by,
            time_frame: self.time_frame,
            chain: self.chain,
            platforms: self
                .platforms
                .ok_or_else(|| BuildError::missing_field("platforms"))?,
            dex_paid: self.dex_paid,
            freeze_authority_disabled: self.freeze_authority_disabled,
            mint_authority_disabled: self.mint_authority_disabled,
            is_renounced: self.is_renounced,
            is_verified: self.is_verified,
            lp_locked: self.lp_locked,
            not_honeypot: self.not_honeypot,
            not_proxy: self.not_proxy,
            hide_bonding_curve: self.hide_bonding_curve,
            hide_bonding_curve_graduated: self.hide_bonding_curve_graduated,
            max_dev_wallet_percent: self.max_dev_wallet_percent,
            max_wallet_percent: self.max_wallet_percent,
            max_tx_percent: self.max_tx_percent,
            min_market_cap: self.min_market_cap,
            max_market_cap: self.max_market_cap,
            min_liquidity: self.min_liquidity,
            max_liquidity: self.max_liquidity,
            min_age_hours: self.min_age_hours,
            max_age_hours: self.max_age_hours,
            max_buy_tax: self.max_buy_tax,
            max_sell_tax: self.max_sell_tax,
            max_transfer_tax: self.max_transfer_tax,
            min_buys5m: self.min_buys5m,
            max_buys5m: self.max_buys5m,
            min_buys1h: self.min_buys1h,
            max_buys1h: self.max_buys1h,
            min_buys6h: self.min_buys6h,
            max_buys6h: self.max_buys6h,
            min_buys24h: self.min_buys24h,
            max_buys24h: self.max_buys24h,
            min_sells5m: self.min_sells5m,
            max_sells5m: self.max_sells5m,
            min_sells1h: self.min_sells1h,
            max_sells1h: self.max_sells1h,
            min_sells6h: self.min_sells6h,
            max_sells6h: self.max_sells6h,
            min_sells24h: self.min_sells24h,
            max_sells24h: self.max_sells24h,
            min_txns5m: self.min_txns5m,
            max_txns5m: self.max_txns5m,
            min_txns1h: self.min_txns1h,
            max_txns1h: self.max_txns1h,
            min_txns6h: self.min_txns6h,
            max_txns6h: self.max_txns6h,
            min_txns24h: self.min_txns24h,
            max_txns24h: self.max_txns24h,
            min_volume5m: self.min_volume5m,
            max_volume5m: self.max_volume5m,
            min_volume1h: self.min_volume1h,
            max_volume1h: self.max_volume1h,
            min_volume6h: self.min_volume6h,
            max_volume6h: self.max_volume6h,
            min_volume24h: self.min_volume24h,
            max_volume24h: self.max_volume24h,
            min_price_change5m: self.min_price_change5m,
            max_price_change5m: self.max_price_change5m,
            min_price_change1h: self.min_price_change1h,
            max_price_change1h: self.max_price_change1h,
            min_price_change6h: self.min_price_change6h,
            max_price_change6h: self.max_price_change6h,
            min_price_change24h: self.min_price_change24h,
            max_price_change24h: self.max_price_change24h,
            has_website: self.has_website,
            has_twitter: self.has_twitter,
            has_telegram: self.has_telegram,
            has_discord: self.has_discord,
            has_any_social: self.has_any_social,
            min_snipers: self.min_snipers,
            max_snipers: self.max_snipers,
            min_bundlers: self.min_bundlers,
            max_bundlers: self.max_bundlers,
            min_insiders: self.min_insiders,
            max_insiders: self.max_insiders,
            min_traders: self.min_traders,
            max_traders: self.max_traders,
            min_sniper_holding_pct: self.min_sniper_holding_pct,
            max_sniper_holding_pct: self.max_sniper_holding_pct,
            min_bundler_holding_pct: self.min_bundler_holding_pct,
            max_bundler_holding_pct: self.max_bundler_holding_pct,
            min_insider_holding_pct: self.min_insider_holding_pct,
            max_insider_holding_pct: self.max_insider_holding_pct,
            min_trader_holding_pct: self.min_trader_holding_pct,
            max_trader_holding_pct: self.max_trader_holding_pct,
            min_dev_holding_pct: self.min_dev_holding_pct,
            max_dev_holding_pct: self.max_dev_holding_pct,
            min_top10holding_pct: self.min_top10holding_pct,
            max_top10holding_pct: self.max_top10holding_pct,
            callers: self
                .callers
                .ok_or_else(|| BuildError::missing_field("callers"))?,
            algos: self
                .algos
                .ok_or_else(|| BuildError::missing_field("algos"))?,
            telegram_connections: self
                .telegram_connections
                .ok_or_else(|| BuildError::missing_field("telegram_connections"))?,
            telegram_senders: self
                .telegram_senders
                .ok_or_else(|| BuildError::missing_field("telegram_senders"))?,
            wallets: self
                .wallets
                .ok_or_else(|| BuildError::missing_field("wallets"))?,
            min_call_count: self.min_call_count,
            max_call_count: self.max_call_count,
        })
    }
}
