//! Synchronous realtime session core.
//!
//! The session owns one injected transport and one receive loop. It implements the
//! observable semantics of `docs/realtime-contract.md`: request-id correlation,
//! logical/physical subscription sharing, windows, delivery queues, recovery,
//! auth, diagnostics, and the live-rule reducer.
//!
//! The API is synchronous so it can be driven by a fake transport and a manual
//! clock in tests. A production async wrapper can feed frames into
//! [`RealtimeSession::receive`], call [`RealtimeSession::advance_time`] from its
//! timer wheel, and forward [`Subscription::events`] receivers to application
//! tasks.

use crate::realtime::canonical::{canonical_json, sha256_hex, sort_value};
use crate::realtime::clock::{Clock, ManualClock, SystemClock};
use crate::realtime::errors::{
    is_cursor_reason, map_reason, ErrorCategory, ErrorCode, RealtimeError,
};
use crate::realtime::protocol::{
    collect_topics, end_cursor_of, normalize_windows, window_id_of, AckWindow, Frame,
};
use crate::realtime::rules::{
    apply_rule_event_owned, canonical_rule_state, delivery_kind, seed_rule_state,
    seed_rule_state_selected, snapshot_key, DeliveryKind, LiveRule, OverflowPolicy,
    ReducerOperation, ResyncReason, ResyncStrategy,
};
use crate::realtime::transport::Transport;
use crate::realtime::typed_rows::ManagedState;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;

pub const PROTOCOL_VERSION: &str = "0.1.0";
const DEFAULT_MAX_REPLAY_EVENTS: usize = 5000;

// ---------------------------------------------------------------------------
// Public value types
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Idle,
    Connecting,
    Open,
    Reconnecting,
    Closing,
    Closed,
}

impl SessionState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Connecting => "connecting",
            Self::Open => "open",
            Self::Reconnecting => "reconnecting",
            Self::Closing => "closing",
            Self::Closed => "closed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthState {
    Anonymous,
    Authenticating,
    Authenticated,
    Deauthenticating,
}

impl AuthState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Anonymous => "anonymous",
            Self::Authenticating => "authenticating",
            Self::Authenticated => "authenticated",
            Self::Deauthenticating => "deauthenticating",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LivenessState {
    Ok,
    Probing,
    Stalled,
}

impl LivenessState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Probing => "probing",
            Self::Stalled => "stalled",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SubscriptionStatus {
    Pending,
    Ready,
    Error,
    Closed,
}

impl SubscriptionStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Ready => "ready",
            Self::Error => "error",
            Self::Closed => "closed",
        }
    }
}

/// One delivered broadcast event.
#[derive(Debug, Clone)]
pub struct RealtimeEvent {
    pub topic: Option<String>,
    pub event: Option<String>,
    pub event_type: Option<String>,
    pub data: Value,
    pub meta: Option<Value>,
    pub raw: Frame,
}

impl RealtimeEvent {
    pub fn from_frame(frame: &Frame) -> Self {
        Self {
            topic: frame
                .get("topic")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned),
            event: frame
                .get("event")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned),
            event_type: frame
                .get("eventType")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned),
            data: frame.get("data").cloned().unwrap_or(Value::Null),
            meta: frame.get("meta").cloned(),
            raw: frame.clone(),
        }
    }

    /// Decode the original wire frame into a generated event type.
    ///
    /// Generated enums are tagged by `event` with `data` as their payload, so a
    /// frame must still carry those fields (it does on the wire).
    pub fn decode<T: DeserializeOwned>(&self) -> Result<T, serde_json::Error> {
        serde_json::from_value(Value::Object(self.raw.clone()))
    }

    /// JSON view used by sinks and conformance matching. `data` is omitted when
    /// absent, matching the reference runtimes.
    pub fn to_value(&self) -> Value {
        let mut map = Map::new();
        if let Some(topic) = &self.topic {
            map.insert("topic".into(), Value::String(topic.clone()));
        }
        if let Some(event) = &self.event {
            map.insert("event".into(), Value::String(event.clone()));
        }
        if let Some(event_type) = &self.event_type {
            map.insert("eventType".into(), Value::String(event_type.clone()));
        }
        if !self.data.is_null() {
            map.insert("data".into(), self.data.clone());
        }
        if let Some(meta) = &self.meta {
            map.insert("meta".into(), meta.clone());
        }
        Value::Object(map)
    }
}

#[derive(Debug, Clone)]
pub struct RealtimeBatch {
    pub events: Vec<RealtimeEvent>,
    pub state: Value,
}

struct SubscriptionInner {
    id: String,
    topic: String,
    key_params: Value,
    params: Value,
    entry_key: String,
    status: SubscriptionStatus,
    error: Option<RealtimeError>,
    close_reason: Option<String>,
    request_id: Option<String>,
    sub_id: Option<String>,
    rule: Option<Rc<LiveRule>>,
    state: Rc<RefCell<ManagedState>>,
    events: VecDeque<RealtimeEvent>,
    batches: VecDeque<RealtimeBatch>,
    resyncs: VecDeque<Value>,
}

/// A consumer handle. Cloning is cheap and observes the same event queue.
#[derive(Clone)]
pub struct Subscription {
    inner: Rc<RefCell<SubscriptionInner>>,
}

impl std::fmt::Debug for Subscription {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Subscription")
            .field("id", &self.id())
            .field("topic", &self.topic())
            .field("status", &self.status())
            .finish()
    }
}

impl Subscription {
    fn new(
        id: String,
        topic: String,
        key_params: Value,
        params: Value,
        entry_key: String,
        rule: Option<Rc<LiveRule>>,
    ) -> Self {
        Self {
            inner: Rc::new(RefCell::new(SubscriptionInner {
                id,
                topic,
                key_params,
                params,
                entry_key,
                status: SubscriptionStatus::Pending,
                error: None,
                close_reason: None,
                request_id: None,
                sub_id: None,
                state: Rc::new(RefCell::new(ManagedState::empty_for(rule.as_deref()))),
                rule,
                events: VecDeque::new(),
                batches: VecDeque::new(),
                resyncs: VecDeque::new(),
            })),
        }
    }

    pub fn id(&self) -> String {
        self.inner.borrow().id.clone()
    }

    pub fn topic(&self) -> String {
        self.inner.borrow().topic.clone()
    }

    pub fn key_params(&self) -> Value {
        self.inner.borrow().key_params.clone()
    }

    pub fn params(&self) -> Value {
        self.inner.borrow().params.clone()
    }

    pub fn status(&self) -> SubscriptionStatus {
        self.inner.borrow().status
    }

    pub fn error(&self) -> Option<RealtimeError> {
        self.inner.borrow().error.clone()
    }

    pub fn close_reason(&self) -> Option<String> {
        self.inner.borrow().close_reason.clone()
    }

    pub fn request_id(&self) -> Option<String> {
        self.inner.borrow().request_id.clone()
    }

    pub fn sub_id(&self) -> Option<String> {
        self.inner.borrow().sub_id.clone()
    }

    /// Receiver for events delivered to this logical handle.
    pub fn events(&self) -> EventReceiver {
        EventReceiver {
            inner: self.inner.clone(),
        }
    }

    /// Pop the next delivered event, if any.
    pub fn next_event(&self) -> Option<RealtimeEvent> {
        self.inner.borrow_mut().events.pop_front()
    }

    pub fn next_batch(&self) -> Option<RealtimeBatch> {
        self.inner.borrow_mut().batches.pop_front()
    }

    pub fn next_resync(&self) -> Option<Value> {
        self.inner.borrow_mut().resyncs.pop_front()
    }

    /// Canonical managed state for the rule attached to this handle.
    pub fn canonical_snapshot(&self) -> Value {
        let inner = self.inner.borrow();
        let state = inner.state.borrow().value();
        canonical_rule_state(&state, inner.rule.as_deref())
    }

    pub fn entry_key(&self) -> String {
        self.inner.borrow().entry_key.clone()
    }

    fn push_event(&self, event: RealtimeEvent) {
        self.inner.borrow_mut().events.push_back(event);
    }

    fn push_batch(&self, batch: RealtimeBatch) {
        self.inner.borrow_mut().batches.push_back(batch);
    }

    fn push_resync(&self, event: Value) {
        self.inner.borrow_mut().resyncs.push_back(event);
    }

    fn set_params(&self, params: Value) {
        self.inner.borrow_mut().params = params;
    }

    fn set_request_id(&self, request_id: Option<String>) {
        self.inner.borrow_mut().request_id = request_id;
    }

    fn set_sub_id(&self, sub_id: Option<String>) {
        self.inner.borrow_mut().sub_id = sub_id;
    }

    fn set_state(&self, state: Rc<RefCell<ManagedState>>, rule: Option<Rc<LiveRule>>) {
        let mut inner = self.inner.borrow_mut();
        inner.state = state;
        inner.rule = rule;
    }

    fn mark_ready(&self) -> bool {
        let mut inner = self.inner.borrow_mut();
        if inner.status == SubscriptionStatus::Pending {
            inner.status = SubscriptionStatus::Ready;
            true
        } else {
            false
        }
    }

    fn mark_error(&self, error: RealtimeError) {
        let mut inner = self.inner.borrow_mut();
        if inner.status != SubscriptionStatus::Closed {
            inner.status = SubscriptionStatus::Error;
            inner.error = Some(error);
        }
    }

    fn mark_closed(&self, reason: &str) {
        let mut inner = self.inner.borrow_mut();
        if inner.status == SubscriptionStatus::Closed {
            return;
        }
        inner.status = SubscriptionStatus::Closed;
        inner.close_reason = Some(reason.to_string());
    }
}

/// Queue-backed receiver for subscription events.
#[derive(Clone)]
pub struct EventReceiver {
    inner: Rc<RefCell<SubscriptionInner>>,
}

impl EventReceiver {
    pub fn next(&self) -> Option<RealtimeEvent> {
        self.inner.borrow_mut().events.pop_front()
    }

    /// Pop the next event and decode its original wire frame as `T`.
    ///
    /// A decode failure consumes the event, matching [`EventReceiver::next`].
    pub fn next_typed<T: DeserializeOwned>(&self) -> Option<Result<T, serde_json::Error>> {
        self.next().map(|event| event.decode())
    }

    pub fn len(&self) -> usize {
        self.inner.borrow().events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn drain(&self) -> Vec<RealtimeEvent> {
        self.inner.borrow_mut().events.drain(..).collect::<Vec<_>>()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TopicAuth {
    None,
    Optional,
    Required,
}

impl TopicAuth {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Optional => "optional",
            Self::Required => "required",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TopicMetadata {
    pub auth: TopicAuth,
    pub auth_owned: bool,
}

impl Default for TopicMetadata {
    fn default() -> Self {
        Self {
            auth: TopicAuth::Optional,
            auth_owned: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SubscribeRequest {
    pub topic: String,
    pub key_params: Value,
    pub params: Value,
}

impl SubscribeRequest {
    pub fn new(topic: impl Into<String>) -> Self {
        Self {
            topic: topic.into(),
            key_params: Value::Object(Map::new()),
            params: Value::Object(Map::new()),
        }
    }
}

/// Snapshot request exposed to an external snapshot provider.
#[derive(Debug, Clone)]
pub struct SnapshotRequest {
    pub operation_id: Option<String>,
    pub params: Value,
    pub topic: String,
    pub sub_id: Option<String>,
    pub reason: ResyncReason,
    pub strategy: ResyncStrategy,
}

#[derive(Debug, Clone)]
pub struct SystemSubscription {
    pub topic: String,
    pub sub_id: String,
    pub routing_topics: BTreeSet<String>,
    pub windows: BTreeMap<String, AckWindow>,
    events: Rc<RefCell<VecDeque<RealtimeEvent>>>,
}

impl SystemSubscription {
    fn new(
        topic: String,
        sub_id: String,
        routing_topics: BTreeSet<String>,
        windows: BTreeMap<String, AckWindow>,
    ) -> Self {
        Self {
            topic,
            sub_id,
            routing_topics,
            windows,
            events: Rc::new(RefCell::new(VecDeque::new())),
        }
    }

    /// Read-only receiver for events routed to this system subscription.
    pub fn events(&self) -> SystemEventReceiver {
        SystemEventReceiver {
            events: self.events.clone(),
        }
    }

    pub fn next_event(&self) -> Option<RealtimeEvent> {
        self.events.borrow_mut().pop_front()
    }

    pub fn event_count(&self) -> usize {
        self.events.borrow().len()
    }

    fn push_event(&self, event: RealtimeEvent) {
        self.events.borrow_mut().push_back(event);
    }
}

/// Queue-backed receiver for auth-owned system subscription events.
#[derive(Clone)]
pub struct SystemEventReceiver {
    events: Rc<RefCell<VecDeque<RealtimeEvent>>>,
}

impl SystemEventReceiver {
    pub fn next(&self) -> Option<RealtimeEvent> {
        self.events.borrow_mut().pop_front()
    }

    pub fn len(&self) -> usize {
        self.events.borrow().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchDiagnostics {
    pub queued: usize,
    pub applied: u64,
    pub coalesced: u64,
    pub max_depth: usize,
}

/// Observable diagnostics. Field names match the cross-language contract.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Diagnostics {
    pub state: String,
    pub generation: u64,
    pub protocol_version: String,
    pub protocol_fingerprint: String,
    pub protocol_fingerprint_algorithm: String,
    pub auth_state: String,
    pub auth_user_id: Option<String>,
    pub auth_generation: u64,
    pub desired_subscriptions: usize,
    pub active_subscriptions: usize,
    pub pending_commands: usize,
    pub pending_subscribes: usize,
    pub pending_updates: usize,
    pub reconnect_attempt: u32,
    pub reconnects: u64,
    pub last_close_code: Option<u16>,
    pub last_close_reason: Option<String>,
    pub last_connected_at_ms: Option<u64>,
    pub last_disconnected_at_ms: Option<u64>,
    pub queue_depth: usize,
    pub queue_high_water: usize,
    pub queue_bytes: usize,
    pub dropped_events: u64,
    pub overflow_count: u64,
    pub rejected_window_frames: u64,
    pub rejected_rows: u64,
    pub last_pong_rtt_ms: Option<u64>,
    pub last_pong_at_ms: Option<u64>,
    pub last_server_timestamp_ms: Option<i64>,
    pub liveness_state: String,
    pub resync: Option<Value>,
    pub batch: BatchDiagnostics,
    pub parser_errors: u64,
    pub protocol_events: usize,
    pub slow_handlers: BTreeMap<String, u64>,
    pub rules: Vec<String>,
}

impl Diagnostics {
    pub fn to_value(&self) -> Value {
        serde_json::to_value(self).expect("diagnostics serialize")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthReason {
    Connect,
    Reconnect,
    Manual,
}

impl AuthReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Connect => "connect",
            Self::Reconnect => "reconnect",
            Self::Manual => "manual",
        }
    }
}

/// Supplies auth tokens when the session needs one.
///
/// The provider is called synchronously from the session thread. It is deliberately
/// minimal: no caching, generation tracking, refresh-in-flight de-duplication, or
/// cross-tab coordination lives here.
pub trait TokenProvider {
    /// Return `Ok(None)` to stay anonymous.
    fn token(&self, reason: AuthReason) -> Result<Option<String>, RealtimeError>;
}

/// Fetches the authoritative REST snapshot used to seed a subscription.
pub type SnapshotFetch =
    Arc<dyn Fn(Option<&str>, &Value, &SnapshotFetchContext) -> Result<Value, RealtimeError>>;

/// Maps the raw snapshot to the rule's WebSocket data shape.
pub type SnapshotSelect = Arc<dyn Fn(Value) -> Value>;

#[derive(Debug, Clone)]
pub struct SnapshotFetchContext {
    pub topic: String,
    pub sub_id: Option<String>,
    pub key_params: Value,
    pub reason: String,
}

#[derive(Clone, Default)]
pub struct SnapshotSubscribeOptions {
    pub fetch: Option<SnapshotFetch>,
    pub operation_id: Option<String>,
    pub snapshot_params: Option<Value>,
    pub select: Option<SnapshotSelect>,
    pub retries: Option<u32>,
}

impl SnapshotSubscribeOptions {
    pub fn new(fetch: SnapshotFetch) -> Self {
        Self {
            fetch: Some(fetch),
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone)]
pub struct SessionConfig {
    pub command_timeout_ms: u64,
    pub reconnect_delay_ms: u64,
    pub max_reconnect_attempts: u32,
    pub batch_window_ms: u64,
    pub max_queued_events: usize,
    pub snapshot_timeout_ms: u64,
    pub liveness_timeout_ms: u64,
    pub max_frame_bytes: usize,
    pub max_json_depth: usize,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            command_timeout_ms: 10_000,
            reconnect_delay_ms: 500,
            max_reconnect_attempts: 5,
            batch_window_ms: 0,
            max_queued_events: 1000,
            snapshot_timeout_ms: 10_000,
            liveness_timeout_ms: 30_000,
            max_frame_bytes: 8 * 1024 * 1024,
            max_json_depth: 64,
        }
    }
}

pub struct SessionOptions {
    pub transport: Box<dyn Transport>,
    pub clock: Box<dyn Clock>,
    pub rules: Vec<LiveRule>,
    pub topics: Option<BTreeMap<String, TopicMetadata>>,
    pub config: SessionConfig,
    pub token_provider: Option<Arc<dyn TokenProvider>>,
    /// Default snapshot fetch used by `subscribe_with_snapshot` and the
    /// generated `bootstrap_*` helpers.
    pub snapshot_provider: Option<SnapshotFetch>,
}

impl SessionOptions {
    pub fn new(transport: Box<dyn Transport>) -> Self {
        Self {
            transport,
            clock: Box::new(SystemClock::new()),
            rules: Vec::new(),
            topics: None,
            config: SessionConfig::default(),
            token_provider: None,
            snapshot_provider: None,
        }
    }

    pub fn with_manual_clock(transport: Box<dyn Transport>, clock: ManualClock) -> Self {
        let mut options = Self::new(transport);
        options.clock = Box::new(clock);
        options
    }

    pub fn with_rules(mut self, rules: impl IntoIterator<Item = LiveRule>) -> Self {
        self.rules = rules.into_iter().collect();
        self
    }

    pub fn with_standard_rules(mut self) -> Self {
        self.rules = crate::realtime::standard_rules::standard_rules();
        self
    }

    pub fn with_topics(mut self, topics: BTreeMap<String, TopicMetadata>) -> Self {
        self.topics = Some(topics);
        self
    }

    pub fn with_config(mut self, config: SessionConfig) -> Self {
        self.config = config;
        self
    }

    pub fn with_token_provider(mut self, provider: Arc<dyn TokenProvider>) -> Self {
        self.token_provider = Some(provider);
        self
    }

    pub fn with_snapshot_provider(mut self, provider: SnapshotFetch) -> Self {
        self.snapshot_provider = Some(provider);
        self
    }
}

// ---------------------------------------------------------------------------
// Internal state
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PendingKind {
    Subscribe,
    Unsubscribe,
    UpdateParams,
    UpdateSource,
    Auth,
    Deauth,
    Ping,
}

impl PendingKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Subscribe => "subscribe",
            Self::Unsubscribe => "unsubscribe",
            Self::UpdateParams => "update_params",
            Self::UpdateSource => "update_source",
            Self::Auth => "auth",
            Self::Deauth => "deauth",
            Self::Ping => "ping",
        }
    }
}

#[derive(Debug, Clone)]
struct PendingCommand {
    kind: PendingKind,
    request_id: String,
    entry_key: Option<String>,
    timer: Option<u64>,
    token: Option<String>,
    sent_at_ms: Option<u64>,
}

#[derive(Debug, Clone)]
struct QueuedFrame {
    frame: Frame,
    snapshot_key: Option<String>,
}

#[derive(Debug, Clone)]
struct Updating {
    buffer: Vec<Frame>,
    previous: Value,
}

#[derive(Clone)]
struct BootstrapConfig {
    fetch: SnapshotFetch,
    operation_id: Option<String>,
    snapshot_params: Option<Value>,
    select: Option<SnapshotSelect>,
    retries: Option<u32>,
}

struct Entry {
    topic: String,
    key_params: Value,
    params: Value,
    rule: Option<Rc<LiveRule>>,
    state: Rc<RefCell<ManagedState>>,
    request_id: Option<String>,
    pending_request_id: Option<String>,
    sub_id: Option<String>,
    windows: BTreeMap<String, AckWindow>,
    routing_topics: BTreeSet<String>,
    source_states: BTreeMap<String, Value>,
    ready: bool,
    handles: Vec<String>,
    queue: VecDeque<QueuedFrame>,
    flush_timer: Option<u64>,
    updating: Option<Updating>,
    resyncing: bool,
    awaiting_snapshot: bool,
    resync_reason: Option<ResyncReason>,
    replay: VecDeque<Frame>,
    last_resync: Option<Value>,
    error: Option<RealtimeError>,
    generation: u64,
    bootstrap: Option<BootstrapConfig>,
    bootstrapped: bool,
    bootstrapping: bool,
    bootstrap_epoch: u64,
}

impl Entry {
    fn new(
        topic: String,
        key_params: Value,
        params: Value,
        rule: Option<Rc<LiveRule>>,
        generation: u64,
    ) -> Self {
        let state = Rc::new(RefCell::new(ManagedState::empty_for(rule.as_deref())));
        let mut routing_topics = BTreeSet::new();
        routing_topics.insert(topic.clone());
        Self {
            topic,
            key_params,
            params,
            rule,
            request_id: None,
            pending_request_id: None,
            sub_id: None,
            windows: BTreeMap::new(),
            routing_topics,
            source_states: BTreeMap::new(),
            ready: false,
            handles: Vec::new(),
            state,
            queue: VecDeque::new(),
            flush_timer: None,
            updating: None,
            resyncing: false,
            awaiting_snapshot: false,
            resync_reason: None,
            replay: VecDeque::new(),
            last_resync: None,
            error: None,
            generation,
            bootstrap: None,
            bootstrapped: false,
            bootstrapping: false,
            bootstrap_epoch: 0,
        }
    }
}

#[derive(Debug, Clone)]
enum TimerAction {
    CommandTimeout { request_id: String },
    EntryFlush { entry_key: String },
    Reconnect,
    SnapshotTimeout { entry_key: String, seq: u64 },
}

#[derive(Debug, Clone)]
struct Timer {
    id: u64,
    at_ms: u64,
    seq: u64,
    action: TimerAction,
    cancelled: bool,
}

#[derive(Debug, Clone)]
struct SnapshotRequestInternal {
    seq: u64,
    entry_key: String,
    params: Value,
    reason: ResyncReason,
    strategy: ResyncStrategy,
    operation_id: Option<String>,
    topic: String,
    sub_id: Option<String>,
    attempts: u32,
    timer: Option<u64>,
}

// ---------------------------------------------------------------------------
// Session
// ---------------------------------------------------------------------------

pub struct RealtimeSession {
    config: SessionConfig,
    clock: Box<dyn Clock>,
    transport: Box<dyn Transport>,
    rules: BTreeMap<String, LiveRule>,
    rule_order: Vec<String>,
    topics: Option<BTreeMap<String, TopicMetadata>>,
    token_provider: Option<Arc<dyn TokenProvider>>,
    snapshot_provider: Option<SnapshotFetch>,
    protocol_version: String,
    protocol_fingerprint: String,

    state: SessionState,
    generation: u64,
    reconnects: u64,
    reconnect_attempt: u32,
    last_close_code: Option<u16>,
    last_close_reason: Option<String>,
    last_connected_at_ms: Option<u64>,
    last_disconnected_at_ms: Option<u64>,

    auth_state: AuthState,
    auth_user_id: Option<String>,
    auth_token: Option<String>,
    auth_generation: u64,

    dropped_events: u64,
    overflow_count: u64,
    rejected_window_frames: u64,
    rejected_rows: u64,
    queue_high_water: usize,
    applied_events: u64,
    coalesced_snapshots: u64,
    parser_errors: u64,

    last_pong_at_ms: Option<u64>,
    last_pong_rtt_ms: Option<u64>,
    last_server_timestamp_ms: Option<i64>,
    liveness_state: LivenessState,

    entries: BTreeMap<String, Entry>,
    handles: BTreeMap<String, Subscription>,
    pending: BTreeMap<String, PendingCommand>,
    system_subscriptions: Vec<SystemSubscription>,
    protocol_events: Vec<Value>,
    protocol_event_total: u64,
    timers: Vec<Timer>,
    snapshot_request: Option<SnapshotRequestInternal>,

    request_counter: u64,
    sub_counter: u64,
    timer_counter: u64,
    snapshot_counter: u64,
    closed: bool,
}

impl RealtimeSession {
    pub fn new(options: SessionOptions) -> Result<Self, RealtimeError> {
        let mut rules = BTreeMap::new();
        let mut rule_order = Vec::new();
        for rule in options.rules {
            if rules.contains_key(&rule.id) {
                return Err(RealtimeError::new(
                    ErrorCategory::Unsupported,
                    ErrorCode::UnsupportedValue,
                )
                .with_message(format!("duplicate live rule id {}", rule.id)));
            }
            rule_order.push(rule.id.clone());
            rules.insert(rule.id.clone(), rule);
        }
        let fingerprint =
            compute_fingerprint(rules.values(), options.topics.as_ref(), PROTOCOL_VERSION);
        Ok(Self {
            config: options.config,
            clock: options.clock,
            transport: options.transport,
            rules,
            rule_order,
            topics: options.topics,
            token_provider: options.token_provider,
            snapshot_provider: options.snapshot_provider,
            protocol_version: PROTOCOL_VERSION.to_string(),
            protocol_fingerprint: fingerprint,
            state: SessionState::Idle,
            generation: 1,
            reconnects: 0,
            reconnect_attempt: 0,
            last_close_code: None,
            last_close_reason: None,
            last_connected_at_ms: None,
            last_disconnected_at_ms: None,
            auth_state: AuthState::Anonymous,
            auth_user_id: None,
            auth_token: None,
            auth_generation: 0,
            dropped_events: 0,
            overflow_count: 0,
            rejected_window_frames: 0,
            rejected_rows: 0,
            queue_high_water: 0,
            applied_events: 0,
            coalesced_snapshots: 0,
            parser_errors: 0,
            last_pong_at_ms: None,
            last_pong_rtt_ms: None,
            last_server_timestamp_ms: None,
            liveness_state: LivenessState::Ok,
            entries: BTreeMap::new(),
            handles: BTreeMap::new(),
            pending: BTreeMap::new(),
            system_subscriptions: Vec::new(),
            protocol_events: Vec::new(),
            protocol_event_total: 0,
            timers: Vec::new(),
            snapshot_request: None,
            request_counter: 0,
            sub_counter: 0,
            timer_counter: 0,
            snapshot_counter: 0,
            closed: false,
        })
    }

    pub fn protocol_version(&self) -> &str {
        &self.protocol_version
    }

    /// The fingerprint hash algorithm.
    pub fn protocol_fingerprint_algorithm(&self) -> &str {
        "sha256"
    }

    pub fn protocol_fingerprint(&self) -> &str {
        &self.protocol_fingerprint
    }

    pub fn state(&self) -> &'static str {
        self.state.as_str()
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn is_closed(&self) -> bool {
        self.closed
    }

    pub fn handle(&self, id: &str) -> Option<Subscription> {
        self.handles.get(id).cloned()
    }

    pub fn system_subscriptions(&self) -> &[SystemSubscription] {
        &self.system_subscriptions
    }

    pub fn protocol_events(&self) -> &[Value] {
        &self.protocol_events
    }

    pub fn next_protocol_event(&mut self) -> Option<Value> {
        if self.protocol_events.is_empty() {
            None
        } else {
            Some(self.protocol_events.remove(0))
        }
    }

    pub fn take_protocol_events(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.protocol_events)
    }

    /// Remove and return the next `resync` protocol event.
    pub fn next_resync_event(&mut self) -> Option<Value> {
        let position = self
            .protocol_events
            .iter()
            .position(|event| event.get("type").and_then(Value::as_str) == Some("resync"))?;
        Some(self.protocol_events.remove(position))
    }

    pub fn pending_snapshot_request(&self) -> Option<SnapshotRequest> {
        self.snapshot_request
            .as_ref()
            .map(|request| SnapshotRequest {
                operation_id: request.operation_id.clone(),
                params: request.params.clone(),
                topic: request.topic.clone(),
                sub_id: request.sub_id.clone(),
                reason: request.reason,
                strategy: request.strategy,
            })
    }

    // ------------------------------------------------------------------
    // Commands
    // ------------------------------------------------------------------

    pub fn subscribe(&mut self, topic: &str) -> Subscription {
        self.subscribe_request(SubscribeRequest::new(topic))
    }

    pub fn subscribe_with(
        &mut self,
        topic: &str,
        key_params: Value,
        params: Value,
    ) -> Subscription {
        self.subscribe_request(SubscribeRequest {
            topic: topic.to_string(),
            key_params,
            params,
        })
    }

    pub fn subscribe_request(&mut self, request: SubscribeRequest) -> Subscription {
        self.subscribe_request_internal(request, None)
    }

    /// Subscribe and seed the rule's reducer from a REST snapshot before the
    /// handle becomes ready. WebSocket frames received during the fetch are
    /// buffered and replayed on top of the snapshot.
    pub fn subscribe_with_snapshot(
        &mut self,
        topic: &str,
        key_params: Value,
        params: Value,
        options: SnapshotSubscribeOptions,
    ) -> Subscription {
        self.subscribe_request_internal(
            SubscribeRequest {
                topic: topic.to_string(),
                key_params,
                params,
            },
            Some(options),
        )
    }

    pub fn subscribe_request_with_snapshot(
        &mut self,
        request: SubscribeRequest,
        options: SnapshotSubscribeOptions,
    ) -> Subscription {
        self.subscribe_request_internal(request, Some(options))
    }

    fn subscribe_request_internal(
        &mut self,
        request: SubscribeRequest,
        options: Option<SnapshotSubscribeOptions>,
    ) -> Subscription {
        self.sub_counter += 1;
        let handle_id = format!("sub_{}", self.sub_counter);
        let key_params = normalize_object(request.key_params.clone());
        let params = normalize_object(request.params.clone());

        if self.closed {
            return self.make_failed_handle(
                handle_id,
                &request,
                key_params,
                params,
                RealtimeError::new(ErrorCategory::Lifecycle, ErrorCode::SessionClosed)
                    .with_message("session is closed"),
            );
        }

        let rule = self.resolve_rule(&request.topic);
        let topic_meta = self.resolve_topic_meta(&request.topic);

        if self.topics.is_some() && topic_meta.is_none() {
            return self.make_failed_handle(
                handle_id,
                &request,
                key_params,
                params,
                RealtimeError::new(ErrorCategory::Protocol, ErrorCode::ProtocolUnknownTopic)
                    .with_message(format!("unknown topic {}", request.topic))
                    .with_topic(request.topic.clone()),
            );
        }

        if self.auth_required(&request.topic, rule.as_ref())
            && self.auth_state != AuthState::Authenticated
        {
            return self.make_failed_handle(
                handle_id,
                &request,
                key_params,
                params,
                RealtimeError::new(ErrorCategory::Subscription, ErrorCode::AuthRequired)
                    .with_message(format!("topic {} requires authentication", request.topic))
                    .with_topic(request.topic.clone()),
            );
        }

        let bootstrap = match options {
            None => None,
            Some(options) => {
                let Some(fetch) = options
                    .fetch
                    .clone()
                    .or_else(|| self.snapshot_provider.clone())
                else {
                    return self.make_failed_handle(
                        handle_id,
                        &request,
                        key_params,
                        params,
                        RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed)
                            .with_message(format!(
                                "snapshot fetch is not configured for topic {}",
                                request.topic
                            ))
                            .with_topic(request.topic.clone()),
                    );
                };
                let Some(rule_ref) = rule.as_ref() else {
                    return self.make_failed_handle(
                        handle_id,
                        &request,
                        key_params,
                        params,
                        RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed)
                            .with_message(format!(
                                "topic {} has no reducer rule to seed",
                                request.topic
                            ))
                            .with_topic(request.topic.clone()),
                    );
                };
                if rule_ref.events.is_empty() {
                    return self.make_failed_handle(
                        handle_id,
                        &request,
                        key_params,
                        params,
                        RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed)
                            .with_message(format!(
                                "topic {} has no reducer operation to seed",
                                request.topic
                            ))
                            .with_topic(request.topic.clone()),
                    );
                }
                let operation_id = options
                    .operation_id
                    .clone()
                    .or_else(|| rule_ref.resync.operation_id.clone());
                let Some(operation_id) = operation_id else {
                    return self.make_failed_handle(
                        handle_id,
                        &request,
                        key_params,
                        params,
                        RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed)
                            .with_message(format!(
                                "topic {} has no snapshot operation",
                                request.topic
                            ))
                            .with_topic(request.topic.clone()),
                    );
                };
                Some(BootstrapConfig {
                    fetch,
                    operation_id: Some(operation_id),
                    snapshot_params: options.snapshot_params,
                    select: options.select,
                    retries: options.retries,
                })
            }
        };

        self.ensure_open();
        let logical_key = logical_key(&request.topic, &key_params);

        if bootstrap.is_some() {
            if let Some(entry) = self.entries.get(&logical_key) {
                if entry.bootstrap.is_none() {
                    return self.make_failed_handle(
                        handle_id,
                        &request,
                        key_params,
                        params,
                        RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed)
                            .with_message(format!(
                                "topic {} is already subscribed without snapshot bootstrap; unsubscribe it first",
                                request.topic
                            ))
                            .with_topic(request.topic.clone()),
                    );
                }
            }
        }

        if let Some(entry) = self.entries.get(&logical_key) {
            if entry.params != params {
                let previous = entry.params.clone();
                self.entries
                    .get_mut(&logical_key)
                    .expect("entry exists")
                    .params = params.clone();
                let _ = self.begin_update_params(&logical_key, previous);
            }
        } else {
            let mut entry = Entry::new(
                request.topic.clone(),
                key_params.clone(),
                params.clone(),
                rule.clone().map(Rc::new),
                self.generation,
            );
            entry.bootstrap = bootstrap;
            self.entries.insert(logical_key.clone(), entry);
            self.send_subscribe(&logical_key);
        }

        let entry = self.entries.get(&logical_key).expect("entry exists");
        let handle = Subscription::new(
            handle_id.clone(),
            request.topic.clone(),
            key_params,
            entry.params.clone(),
            logical_key.clone(),
            rule.map(Rc::new),
        );
        handle.set_request_id(entry.request_id.clone());
        handle.set_sub_id(entry.sub_id.clone());
        handle.set_state(entry.state.clone(), entry.rule.clone());
        if entry.ready && !entry.bootstrapping && (entry.bootstrap.is_none() || entry.bootstrapped)
        {
            handle.mark_ready();
        } else if let Some(error) = entry.error.clone() {
            handle.mark_error(error);
        }

        self.entries
            .get_mut(&logical_key)
            .expect("entry exists")
            .handles
            .push(handle_id.clone());
        self.handles.insert(handle_id, handle.clone());
        handle
    }

    fn make_failed_handle(
        &mut self,
        handle_id: String,
        request: &SubscribeRequest,
        key_params: Value,
        params: Value,
        error: RealtimeError,
    ) -> Subscription {
        let handle = Subscription::new(
            handle_id.clone(),
            request.topic.clone(),
            key_params,
            params,
            String::new(),
            self.resolve_rule(&request.topic).map(Rc::new),
        );
        handle.mark_error(error);
        self.handles.insert(handle_id, handle.clone());
        handle
    }

    pub fn unsubscribe(&mut self, id: &str) -> Result<(), RealtimeError> {
        let Some(handle) = self.handles.get(id).cloned() else {
            return Err(
                RealtimeError::new(ErrorCategory::Lifecycle, ErrorCode::CommandRejected)
                    .with_message(format!("unknown handle {id}")),
            );
        };
        if handle.status() == SubscriptionStatus::Closed {
            return Ok(());
        }
        let entry_key = handle.entry_key();
        if entry_key.is_empty() || !self.entries.contains_key(&entry_key) {
            handle.mark_closed("unsubscribe");
            return Ok(());
        }

        let (last, sub_id) = {
            let entry = self.entries.get_mut(&entry_key).expect("entry exists");
            entry.handles.retain(|candidate| candidate != id);
            (entry.handles.is_empty(), entry.sub_id.clone())
        };
        handle.mark_closed("unsubscribe");

        if !last {
            return Ok(());
        }
        match sub_id {
            Some(sub_id) => {
                let mut frame = Map::new();
                frame.insert("type".into(), Value::String("unsubscribe".into()));
                frame.insert("subId".into(), Value::String(sub_id));
                self.send_command(frame, PendingKind::Unsubscribe, Some(entry_key), None);
                Ok(())
            }
            None => {
                self.close_entry(&entry_key, "unsubscribe");
                Ok(())
            }
        }
    }

    pub fn update_params(&mut self, id: &str, params: Value) -> Result<(), RealtimeError> {
        let Some(handle) = self.handles.get(id) else {
            return Err(
                RealtimeError::new(ErrorCategory::Lifecycle, ErrorCode::CommandRejected)
                    .with_message(format!("unknown handle {id}")),
            );
        };
        let entry_key = handle.entry_key();
        let params = normalize_object(params);
        let previous = {
            let Some(entry) = self.entries.get(&entry_key) else {
                return Err(RealtimeError::new(
                    ErrorCategory::Lifecycle,
                    ErrorCode::CommandRejected,
                )
                .with_message("subscription is not active"));
            };
            if entry.sub_id.is_none() || entry.updating.is_some() {
                return Err(RealtimeError::new(
                    ErrorCategory::Unsupported,
                    ErrorCode::UnsupportedValue,
                )
                .with_message(
                    "update_params requires an acknowledged, non-updating subscription",
                ));
            }
            entry.params.clone()
        };
        {
            let entry = self.entries.get_mut(&entry_key).expect("entry exists");
            entry.params = params.clone();
        }
        handle.set_params(params.clone());
        self.begin_update_params(&entry_key, previous)
    }

    /// Replace one source on an acknowledged page subscription.
    ///
    /// Sends `{type:"update_source", subId, source, params, requestId}` and stores
    /// the acknowledged source state on the entry. The synchronous core returns
    /// as soon as the frame is written; ack/error/timeout arrive through
    /// [`RealtimeSession::receive`] and [`RealtimeSession::advance_time`].
    pub fn update_source(
        &mut self,
        id: &str,
        source: &str,
        params: Value,
    ) -> Result<(), RealtimeError> {
        let Some(handle) = self.handles.get(id) else {
            return Err(
                RealtimeError::new(ErrorCategory::Lifecycle, ErrorCode::CommandRejected)
                    .with_message(format!("unknown handle {id}")),
            );
        };
        let entry_key = handle.entry_key();
        let sub_id = {
            let Some(entry) = self.entries.get(&entry_key) else {
                return Err(RealtimeError::new(
                    ErrorCategory::Lifecycle,
                    ErrorCode::CommandRejected,
                )
                .with_message("subscription is not active"));
            };
            entry.sub_id.clone()
        };
        let Some(sub_id) = sub_id else {
            return Err(RealtimeError::new(
                ErrorCategory::Unsupported,
                ErrorCode::UnsupportedValue,
            )
            .with_message("updateSource requires an active backend subscription"));
        };
        let mut frame = Map::new();
        frame.insert("type".into(), Value::String("update_source".into()));
        frame.insert("subId".into(), Value::String(sub_id));
        frame.insert("source".into(), Value::String(source.to_string()));
        frame.insert("params".into(), normalize_object(params));
        self.send_command(frame, PendingKind::UpdateSource, Some(entry_key), None);
        Ok(())
    }

    /// Source state stored from a `source_updated` acknowledgement.
    pub fn source_state(&self, id: &str, source: &str) -> Option<Value> {
        let entry_key = self.handles.get(id)?.entry_key();
        self.entries
            .get(&entry_key)?
            .source_states
            .get(source)
            .cloned()
    }

    pub fn source_states(&self, id: &str) -> Option<BTreeMap<String, Value>> {
        let entry_key = self.handles.get(id)?.entry_key();
        Some(self.entries.get(&entry_key)?.source_states.clone())
    }

    fn begin_update_params(
        &mut self,
        entry_key: &str,
        previous: Value,
    ) -> Result<(), RealtimeError> {
        let (sub_id, params) = {
            let Some(entry) = self.entries.get(entry_key) else {
                return Err(RealtimeError::new(
                    ErrorCategory::Lifecycle,
                    ErrorCode::CommandRejected,
                ));
            };
            let Some(sub_id) = entry.sub_id.clone() else {
                return Err(RealtimeError::new(
                    ErrorCategory::Unsupported,
                    ErrorCode::UnsupportedValue,
                )
                .with_message("subscription has no subId"));
            };
            if entry.updating.is_some() {
                return Err(RealtimeError::new(
                    ErrorCategory::Lifecycle,
                    ErrorCode::CommandRejected,
                )
                .with_message("a param update is already pending"));
            }
            (sub_id, entry.params.clone())
        };

        let mut frame = Map::new();
        frame.insert("type".into(), Value::String("update_params".into()));
        frame.insert("subId".into(), Value::String(sub_id));
        frame.insert("params".into(), params);
        self.send_command(
            frame,
            PendingKind::UpdateParams,
            Some(entry_key.to_string()),
            None,
        );
        if let Some(entry) = self.entries.get_mut(entry_key) {
            entry.updating = Some(Updating {
                buffer: Vec::new(),
                previous,
            });
        }
        Ok(())
    }

    /// Mark the session open and authenticate through the configured token provider.
    ///
    /// With no provider this is equivalent to opening the session lazily on the
    /// first command. `Ok(())` also means the provider chose to stay anonymous.
    pub fn connect(&mut self) -> Result<(), RealtimeError> {
        if self.closed {
            return Err(RealtimeError::new(
                ErrorCategory::Lifecycle,
                ErrorCode::SessionClosed,
            ));
        }
        self.ensure_open();
        self.authenticate_with_provider(AuthReason::Connect)
    }

    /// Ask the configured provider for a token and send `auth` when it returns one.
    ///
    /// This is the only place the provider is consulted. It is intentionally
    /// synchronous and has no retry, refresh, or generation logic.
    pub fn authenticate_with_provider(&mut self, reason: AuthReason) -> Result<(), RealtimeError> {
        let Some(provider) = self.token_provider.clone() else {
            return Ok(());
        };
        if self.auth_state == AuthState::Authenticated {
            return Ok(());
        }
        match provider.token(reason) {
            Ok(Some(token)) => self.auth(&token),
            Ok(None) => Ok(()),
            Err(error) => {
                self.auth_state = AuthState::Anonymous;
                self.emit_protocol(json!({
                    "type": "subscription-error",
                    "error": error.to_value(),
                }));
                Err(error)
            }
        }
    }

    pub fn auth(&mut self, token: &str) -> Result<(), RealtimeError> {
        if self.closed {
            return Err(RealtimeError::new(
                ErrorCategory::Lifecycle,
                ErrorCode::SessionClosed,
            ));
        }
        if matches!(
            self.auth_state,
            AuthState::Authenticating | AuthState::Deauthenticating
        ) {
            return Err(
                RealtimeError::new(ErrorCategory::Auth, ErrorCode::AuthFailed)
                    .with_message("auth or deauth is already pending"),
            );
        }
        self.ensure_open();
        self.auth_state = AuthState::Authenticating;
        self.request_counter += 1;
        let local_key = format!("auth-local-{}", self.request_counter);
        let timer = self.schedule(
            self.config.command_timeout_ms,
            TimerAction::CommandTimeout {
                request_id: local_key.clone(),
            },
        );
        self.pending.insert(
            local_key.clone(),
            PendingCommand {
                kind: PendingKind::Auth,
                request_id: local_key,
                entry_key: None,
                timer: Some(timer),
                token: Some(token.to_string()),
                sent_at_ms: None,
            },
        );
        let mut frame = Map::new();
        frame.insert("type".into(), Value::String("auth".into()));
        frame.insert("token".into(), Value::String(token.to_string()));
        self.send_frame(&frame);
        Ok(())
    }

    pub fn deauth(&mut self) -> Result<(), RealtimeError> {
        if self.auth_state != AuthState::Authenticated {
            return Err(
                RealtimeError::new(ErrorCategory::Auth, ErrorCode::AuthFailed)
                    .with_message("not authenticated"),
            );
        }
        self.auth_state = AuthState::Deauthenticating;
        let mut frame = Map::new();
        frame.insert("type".into(), Value::String("unauth".into()));
        self.send_command(frame, PendingKind::Deauth, None, None);
        Ok(())
    }

    pub fn ping(&mut self) -> Result<String, RealtimeError> {
        if self.closed {
            return Err(RealtimeError::new(
                ErrorCategory::Lifecycle,
                ErrorCode::SessionClosed,
            ));
        }
        self.ensure_open();
        let mut frame = Map::new();
        frame.insert("type".into(), Value::String("ping".into()));
        let sent_at = self.clock.now_ms();
        let request_id = self.send_command(frame, PendingKind::Ping, None, None);
        if let Some(command) = self.pending.get_mut(&request_id) {
            command.sent_at_ms = Some(sent_at);
        }
        self.liveness_state = LivenessState::Probing;
        Ok(request_id)
    }

    pub fn close(&mut self) {
        if self.closed {
            return;
        }
        self.closed = true;
        self.state = SessionState::Closed;
        for timer in &mut self.timers {
            timer.cancelled = true;
        }
        self.timers.clear();
        let keys: Vec<String> = self.entries.keys().cloned().collect();
        for key in keys {
            self.close_entry(&key, "session-close");
        }
        self.pending.clear();
        self.system_subscriptions.clear();
        self.snapshot_request = None;
        self.transport.close(1000, "session close");
    }

    // ------------------------------------------------------------------
    // Inbound frames
    // ------------------------------------------------------------------

    pub fn receive_json(&mut self, text: &str) {
        if self.closed {
            return;
        }
        if text.len() > self.config.max_frame_bytes {
            self.emit_protocol(json!({
                "type": "frame-too-large",
                "bytes": text.len(),
                "limit": self.config.max_frame_bytes,
            }));
            return;
        }
        if exceeds_text_depth(text, self.config.max_json_depth) {
            self.emit_frame_too_deep();
            return;
        }
        match serde_json::from_str::<Value>(text) {
            Ok(value) => self.receive_parsed(value),
            Err(error) => {
                self.parser_errors += 1;
                self.emit_protocol(json!({
                    "type": "malformed",
                    "raw": text,
                    "error": {
                        "category": "protocol",
                        "code": "PROTOCOL_MALFORMED_FRAME",
                        "message": error.to_string(),
                    }
                }));
            }
        }
    }

    pub fn receive(&mut self, value: Value) {
        if self.closed {
            return;
        }
        let bytes = estimated_json_bytes(&value);
        if bytes > self.config.max_frame_bytes {
            self.emit_protocol(json!({
                "type": "frame-too-large",
                "bytes": bytes,
                "limit": self.config.max_frame_bytes,
            }));
            return;
        }
        self.receive_parsed(value);
    }

    fn emit_frame_too_deep(&mut self) {
        self.emit_protocol(json!({
            "type": "frame-too-deep",
            "depth": self.config.max_json_depth.saturating_add(1),
            "limit": self.config.max_json_depth,
        }));
    }

    fn receive_parsed(&mut self, value: Value) {
        if self.closed {
            return;
        }
        if exceeds_depth(&value, self.config.max_json_depth) {
            self.emit_frame_too_deep();
            return;
        }
        let Some(frame) = value.as_object().cloned() else {
            self.parser_errors += 1;
            self.emit_protocol(json!({
                "type": "malformed",
                "raw": value,
                "error": {
                    "category": "protocol",
                    "code": "PROTOCOL_MALFORMED_FRAME",
                    "message": "frame is not an object",
                }
            }));
            return;
        };

        let Some(kind) = frame
            .get("type")
            .and_then(Value::as_str)
            .map(str::to_string)
        else {
            if frame.get("topic").and_then(Value::as_str).is_some() {
                self.on_broadcast(frame);
            } else {
                self.emit_protocol(
                    json!({"type": "unknown-control", "frame": Value::Object(frame)}),
                );
            }
            return;
        };

        match kind.as_str() {
            "subscribed" => self.on_subscribed(frame),
            "unsubscribed" => self.on_unsubscribed(frame),
            "params_updated" => self.on_params_updated(frame),
            "source_updated" => self.on_source_updated(frame),
            "auth_success" => self.on_auth_success(frame),
            "auth_error" => self.on_auth_error(frame),
            "unauth_success" => self.on_unauth_success(frame),
            "pong" => self.on_pong(frame),
            "error" => self.on_error(frame),
            _ => {
                if frame.get("topic").and_then(Value::as_str).is_some() {
                    let mut broadcast = frame;
                    if !broadcast.contains_key("event") {
                        broadcast.insert("event".into(), Value::String(kind));
                    }
                    self.on_broadcast(broadcast);
                } else {
                    self.emit_protocol(
                        json!({"type": "unknown-control", "frame": Value::Object(frame)}),
                    );
                }
            }
        }
    }

    fn on_subscribed(&mut self, frame: Frame) {
        let request_id = string_field(&frame, "requestId");
        if let Some(command) = self.take_pending_of(request_id.as_deref(), PendingKind::Subscribe) {
            let Some(entry_key) = command.entry_key else {
                return;
            };
            let Some(sub_id) = string_field(&frame, "subId") else {
                self.fail_entry(
                    &entry_key,
                    RealtimeError::new(ErrorCategory::Protocol, ErrorCode::ProtocolMalformedFrame)
                        .with_message("subscribed control is missing subId"),
                );
                return;
            };
            let windows = normalize_windows(frame.get("windows"));
            let routing_topics = collect_topics(&Value::Object(frame.clone()));
            {
                let Some(entry) = self.entries.get_mut(&entry_key) else {
                    return;
                };
                entry.sub_id = Some(sub_id.clone());
                entry.windows = windows;
                entry.routing_topics = routing_topics;
                entry.routing_topics.insert(entry.topic.clone());
                entry.ready = true;
                entry.pending_request_id = None;
                entry.error = None;
                entry.generation = self.generation;
            }

            let entry_request_id = self
                .entries
                .get(&entry_key)
                .and_then(|entry| entry.request_id.clone());
            let has_bootstrap = self
                .entries
                .get(&entry_key)
                .map(|entry| entry.bootstrap.is_some())
                .unwrap_or(false);
            let already_bootstrapped = self
                .entries
                .get(&entry_key)
                .map(|entry| entry.bootstrapped)
                .unwrap_or(false);
            for handle_id in self.entry_handle_ids(&entry_key) {
                if let Some(handle) = self.handles.get(&handle_id) {
                    handle.set_request_id(entry_request_id.clone());
                    handle.set_sub_id(Some(sub_id.clone()));
                    if !has_bootstrap {
                        handle.mark_ready();
                    }
                }
            }
            self.sync_entry_state(&entry_key);

            if has_bootstrap {
                let reason = if self.reconnect_attempt > 0 || already_bootstrapped {
                    "reconnect"
                } else {
                    "initial"
                };
                self.start_bootstrap(&entry_key, reason);
            }

            let should_resync = self
                .entries
                .get(&entry_key)
                .and_then(|entry| entry.rule.as_ref())
                .map(|rule| rule.resync.reset_on.contains(&ResyncReason::Reconnect))
                .unwrap_or(false);
            if !has_bootstrap && self.reconnect_attempt > 0 && should_resync {
                self.start_resync(&entry_key, ResyncReason::Reconnect);
            }
            let all_ready = self.entries.values().all(|entry| {
                entry.handles.is_empty()
                    || (entry.ready
                        && !entry.bootstrapping
                        && (entry.bootstrap.is_none() || entry.bootstrapped))
            });
            if all_ready {
                self.reconnect_attempt = 0;
            }
            return;
        }

        if let Some(topic) = string_field(&frame, "topic") {
            if self
                .resolve_topic_meta(&topic)
                .map(|meta| meta.auth_owned)
                .unwrap_or(false)
            {
                if let Some(sub_id) = string_field(&frame, "subId") {
                    if !self
                        .system_subscriptions
                        .iter()
                        .any(|existing| existing.sub_id == sub_id)
                    {
                        let mut routing_topics = collect_topics(&Value::Object(frame.clone()));
                        routing_topics.insert(topic.clone());
                        self.system_subscriptions.push(SystemSubscription::new(
                            topic.clone(),
                            sub_id.clone(),
                            routing_topics,
                            normalize_windows(frame.get("windows")),
                        ));
                        self.emit_protocol(json!({
                            "type": "system-subscription",
                            "topic": topic,
                            "subId": sub_id,
                        }));
                    }
                }
                return;
            }
        }

        self.emit_protocol(json!({
            "type": "unmatched-request-id",
            "frame": Value::Object(frame),
        }));
    }

    fn on_unsubscribed(&mut self, frame: Frame) {
        let request_id = string_field(&frame, "requestId");
        if let Some(command) = self.take_pending_of(request_id.as_deref(), PendingKind::Unsubscribe)
        {
            if let Some(entry_key) = command.entry_key {
                self.close_entry(&entry_key, "unsubscribe");
            }
            return;
        }
        self.emit_protocol(json!({
            "type": "unmatched-request-id",
            "frame": Value::Object(frame),
        }));
    }

    fn on_params_updated(&mut self, frame: Frame) {
        let request_id = string_field(&frame, "requestId");
        if let Some(command) =
            self.take_pending_of(request_id.as_deref(), PendingKind::UpdateParams)
        {
            let Some(entry_key) = command.entry_key else {
                return;
            };
            let windows = normalize_windows(frame.get("windows"));
            let buffered = {
                let Some(entry) = self.entries.get_mut(&entry_key) else {
                    return;
                };
                entry.windows = windows;
                entry
                    .updating
                    .take()
                    .map(|updating| updating.buffer)
                    .unwrap_or_default()
            };
            for buffered_frame in buffered {
                let accepted = self
                    .entries
                    .get(&entry_key)
                    .map(|entry| accepts_frame(entry, &buffered_frame))
                    .unwrap_or(false);
                if accepted {
                    self.enqueue_or_deliver(&entry_key, buffered_frame);
                }
            }
            return;
        }
        self.emit_protocol(json!({
            "type": "unmatched-request-id",
            "frame": Value::Object(frame),
        }));
    }

    fn on_source_updated(&mut self, frame: Frame) {
        let request_id = string_field(&frame, "requestId");
        if let Some(command) =
            self.take_pending_of(request_id.as_deref(), PendingKind::UpdateSource)
        {
            let Some(entry_key) = command.entry_key else {
                return;
            };
            let source = string_field(&frame, "source").unwrap_or_else(|| "unknown".into());
            let state = frame.get("state").cloned().unwrap_or(Value::Null);
            let topic = {
                let Some(entry) = self.entries.get_mut(&entry_key) else {
                    return;
                };
                entry.source_states.insert(source.clone(), state.clone());
                entry.topic.clone()
            };
            self.emit_protocol(json!({
                "type": "source-updated",
                "topic": topic,
                "source": source,
                "state": state,
            }));
            return;
        }
        self.emit_protocol(json!({
            "type": "unmatched-request-id",
            "frame": Value::Object(frame),
        }));
    }

    fn on_auth_success(&mut self, frame: Frame) {
        let auth_key = self
            .pending
            .iter()
            .find(|(_, command)| command.kind == PendingKind::Auth)
            .map(|(key, _)| key.clone());
        if let Some(key) = auth_key {
            if let Some(command) = self.pending.remove(&key) {
                self.cancel_timer(command.timer);
                if let Some(token) = command.token {
                    self.auth_token = Some(token);
                }
            }
        }

        let previous_user_id = self.auth_user_id.clone();
        self.auth_state = AuthState::Authenticated;
        self.auth_user_id = string_field(&frame, "userId");
        self.auth_generation += 1;

        if previous_user_id.is_some() && previous_user_id != self.auth_user_id {
            self.emit_protocol(json!({
                "type": "auth-changed",
                "previousUserId": previous_user_id,
                "userId": self.auth_user_id,
            }));
            let entry_keys: Vec<String> = self
                .entries
                .iter()
                .filter(|(_, entry)| {
                    entry
                        .rule
                        .as_ref()
                        .map(|rule| rule.resync.reset_on.contains(&ResyncReason::Auth))
                        .unwrap_or(false)
                })
                .map(|(key, _)| key.clone())
                .collect();
            for entry_key in entry_keys {
                let has_bootstrap = self
                    .entries
                    .get(&entry_key)
                    .map(|entry| entry.bootstrap.is_some())
                    .unwrap_or(false);
                if has_bootstrap {
                    self.start_bootstrap(&entry_key, "auth");
                } else {
                    self.start_resync(&entry_key, ResyncReason::Auth);
                }
            }
        }
    }

    fn on_auth_error(&mut self, frame: Frame) {
        let auth_key = self
            .pending
            .iter()
            .find(|(_, command)| command.kind == PendingKind::Auth)
            .map(|(key, _)| key.clone());
        if let Some(key) = auth_key {
            if let Some(command) = self.pending.remove(&key) {
                self.cancel_timer(command.timer);
            }
        }
        self.auth_state = AuthState::Anonymous;
        self.auth_user_id = None;
        self.auth_token = None;
        let message = frame
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("auth failed");
        self.emit_protocol(json!({
            "type": "subscription-error",
            "error": {
                "category": "auth",
                "code": "AUTH_FAILED",
                "message": message,
            }
        }));
    }

    fn on_unauth_success(&mut self, frame: Frame) {
        let request_id = string_field(&frame, "requestId");
        let _ = self.take_pending_of(request_id.as_deref(), PendingKind::Deauth);
        self.auth_state = AuthState::Anonymous;
        self.auth_user_id = None;
        self.auth_token = None;
        self.auth_generation += 1;
        self.system_subscriptions.clear();

        let entry_keys: Vec<String> = self
            .entries
            .iter()
            .filter(|(_, entry)| self.auth_required(&entry.topic, entry.rule.as_deref()))
            .map(|(key, _)| key.clone())
            .collect();
        for entry_key in entry_keys {
            self.close_entry(&entry_key, "deauth");
        }
    }

    fn on_pong(&mut self, frame: Frame) {
        let request_id = string_field(&frame, "requestId");
        let Some(command) = self.take_pending_of(request_id.as_deref(), PendingKind::Ping) else {
            return;
        };
        let now = self.clock.now_ms();
        self.last_pong_at_ms = Some(now);
        self.last_pong_rtt_ms = Some(now.saturating_sub(command.sent_at_ms.unwrap_or(now)));
        if let Some(timestamp) = frame.get("serverTimestampMs") {
            if let Some(value) = timestamp.as_i64() {
                self.last_server_timestamp_ms = Some(value);
            } else if let Some(value) = timestamp.as_u64() {
                self.last_server_timestamp_ms = Some(value as i64);
            }
        }
        self.liveness_state = LivenessState::Ok;
    }

    fn on_error(&mut self, frame: Frame) {
        let request_id = string_field(&frame, "requestId");
        if let Some(command) = self.take_pending_any(request_id.as_deref()) {
            let entry = command
                .entry_key
                .as_ref()
                .and_then(|key| self.entries.get(key));
            let error = error_from_frame(&frame, Some(&command), entry, false);
            match command.kind {
                PendingKind::Subscribe => {
                    if let Some(entry_key) = command.entry_key {
                        self.fail_entry(&entry_key, error);
                    }
                }
                PendingKind::UpdateParams => {
                    if let Some(entry_key) = command.entry_key {
                        let previous = {
                            let Some(entry) = self.entries.get_mut(&entry_key) else {
                                return;
                            };
                            entry.updating.take().map(|updating| updating.previous)
                        };
                        if let Some(previous) = previous {
                            if let Some(entry) = self.entries.get_mut(&entry_key) {
                                entry.params = previous.clone();
                            }
                            for handle_id in self.entry_handle_ids(&entry_key) {
                                if let Some(handle) = self.handles.get(&handle_id) {
                                    handle.set_params(previous.clone());
                                }
                            }
                        }
                        self.emit_protocol(json!({
                            "type": "subscription-error",
                            "topic": self.entries.get(&entry_key).map(|entry| entry.topic.clone()),
                            "error": error.to_value(),
                        }));
                    }
                }
                PendingKind::Auth => {
                    self.auth_state = AuthState::Anonymous;
                    self.auth_user_id = None;
                    self.auth_token = None;
                    self.emit_protocol(json!({
                        "type": "subscription-error",
                        "error": error.to_value(),
                    }));
                }
                PendingKind::Deauth => {
                    self.auth_state = AuthState::Authenticated;
                }
                PendingKind::Ping => {
                    self.liveness_state = LivenessState::Stalled;
                }
                PendingKind::Unsubscribe | PendingKind::UpdateSource => {
                    self.emit_protocol(json!({
                        "type": "subscription-error",
                        "error": error.to_value(),
                    }));
                }
            }
            return;
        }

        if let Some(topic) = string_field(&frame, "topic") {
            let params = frame.get("params").cloned().unwrap_or(Value::Null);
            if let Some(entry_key) = self.find_entry_key(&topic, &params) {
                let entry = self.entries.get(&entry_key);
                let error = error_from_frame(&frame, None, entry, true);
                if let Some(entry) = self.entries.get_mut(&entry_key) {
                    entry.error = Some(error.clone());
                }
                self.emit_protocol(json!({
                    "type": "subscription-error",
                    "topic": topic,
                    "error": error.to_value(),
                }));
                let cursor_reason = frame.get("reason").and_then(Value::as_str);
                let should_resync = self
                    .entries
                    .get(&entry_key)
                    .and_then(|entry| entry.rule.as_ref())
                    .map(|rule| rule.resync.reset_on.contains(&ResyncReason::CursorError))
                    .unwrap_or(false);
                if is_cursor_reason(cursor_reason) && should_resync {
                    self.start_resync(&entry_key, ResyncReason::CursorError);
                }
                return;
            }
        }

        self.emit_protocol(json!({
            "type": "unknown-control",
            "frame": Value::Object(frame),
        }));
    }

    // ------------------------------------------------------------------
    // Routing and delivery
    // ------------------------------------------------------------------

    fn on_broadcast(&mut self, frame: Frame) {
        let Some(topic) = string_field(&frame, "topic") else {
            return;
        };
        let frame_window_id = window_id_of(&frame).map(str::to_string);
        let frame_end_cursor = end_cursor_of(&frame).map(str::to_string);

        let system_delivered = self.deliver_to_system_subscriptions(
            &frame,
            &topic,
            frame_window_id.as_deref(),
            frame_end_cursor.as_deref(),
        );

        let mut candidates = Vec::new();
        for (key, entry) in &self.entries {
            let topic_match = entry.routing_topics.contains(&topic);
            let window_match = frame_window_id
                .as_ref()
                .map(|window_id| {
                    entry
                        .windows
                        .values()
                        .any(|window| &window.window_id == window_id)
                })
                .unwrap_or(false);
            if topic_match || window_match {
                candidates.push(key.clone());
            }
        }

        if candidates.is_empty() {
            if !system_delivered {
                self.emit_protocol(json!({
                    "type": "unknown-topic",
                    "topic": topic,
                    "frame": Value::Object(frame),
                }));
            }
            return;
        }

        let mut accepted = false;
        for entry_key in candidates {
            let Some(entry) = self.entries.get(&entry_key) else {
                continue;
            };
            if !accepts_frame(entry, &frame) {
                continue;
            }
            accepted = true;

            let updating = entry.updating.is_some();
            let resyncing = entry.resyncing || entry.bootstrapping;
            let awaiting_snapshot = entry.awaiting_snapshot;
            let max_replay = entry
                .rule
                .as_ref()
                .and_then(|rule| rule.delivery.max_replay_events)
                .unwrap_or(DEFAULT_MAX_REPLAY_EVENTS);

            if updating {
                if let Some(entry) = self.entries.get_mut(&entry_key) {
                    if let Some(updating) = entry.updating.as_mut() {
                        updating.buffer.push(frame.clone());
                    }
                }
                continue;
            }

            if resyncing {
                let is_snapshot = self.is_snapshot_event(&entry_key, &frame);
                if awaiting_snapshot && is_snapshot {
                    self.complete_snapshot_resync(&entry_key, frame.clone());
                    continue;
                }
                let mut dropped = false;
                if let Some(entry) = self.entries.get_mut(&entry_key) {
                    if entry.replay.len() >= max_replay {
                        entry.replay.pop_front();
                        dropped = true;
                    }
                    entry.replay.push_back(frame.clone());
                }
                if dropped {
                    self.dropped_events += 1;
                }
                continue;
            }

            self.enqueue_or_deliver(&entry_key, frame.clone());
        }

        if !accepted {
            self.rejected_window_frames += 1;
            let mut event = Map::new();
            event.insert("type".into(), Value::String("window-mismatch".into()));
            event.insert("topic".into(), Value::String(topic));
            if let Some(window_id) = frame_window_id {
                event.insert("windowId".into(), Value::String(window_id));
            }
            if let Some(end_cursor) = frame_end_cursor {
                event.insert("endCursor".into(), Value::String(end_cursor));
            }
            self.emit_protocol(Value::Object(event));
        }
    }

    /// Deliver to auth-owned read-only system subscriptions. Returns whether any
    /// system subscription accepted the frame.
    fn deliver_to_system_subscriptions(
        &self,
        frame: &Frame,
        topic: &str,
        frame_window_id: Option<&str>,
        frame_end_cursor: Option<&str>,
    ) -> bool {
        let mut delivered = false;
        for subscription in &self.system_subscriptions {
            if !subscription.routing_topics.contains(topic) {
                continue;
            }
            if let Some(window_id) = frame_window_id {
                if !subscription.windows.is_empty() {
                    let Some(window) = subscription
                        .windows
                        .values()
                        .find(|window| window.window_id == window_id)
                    else {
                        continue;
                    };
                    if let (Some(frame_cursor), Some(window_cursor)) =
                        (frame_end_cursor, window.end_cursor.as_deref())
                    {
                        if frame_cursor != window_cursor {
                            continue;
                        }
                    }
                }
            }
            delivered = true;
            subscription.push_event(RealtimeEvent::from_frame(frame));
        }
        delivered
    }

    fn enqueue_or_deliver(&mut self, entry_key: &str, frame: Frame) {
        let (kind, window_ms, max_queued, policy) = {
            let Some(entry) = self.entries.get(entry_key) else {
                return;
            };
            let event = frame.get("event").and_then(Value::as_str);
            let rule = entry.rule.as_ref();
            (
                delivery_kind(rule.map(|rule| rule.as_ref()), event),
                rule.and_then(|rule| rule.delivery.batch_window_ms)
                    .unwrap_or(self.config.batch_window_ms),
                rule.and_then(|rule| rule.delivery.max_queued_events)
                    .unwrap_or(self.config.max_queued_events),
                rule.and_then(|rule| rule.delivery.overflow)
                    .unwrap_or(OverflowPolicy::DropOldest),
            )
        };

        if kind == DeliveryKind::Immediate || window_ms == 0 {
            let event = self.apply_event(entry_key, &frame);
            self.deliver_events(entry_key, vec![event]);
            return;
        }

        if kind == DeliveryKind::Snapshot {
            let coalescing_key = self
                .entries
                .get(entry_key)
                .and_then(|entry| entry.rule.clone())
                .map(|rule| snapshot_key(Some(&rule), &frame))
                .unwrap_or_else(|| "default".into());
            let coalesced =
                {
                    let Some(entry) = self.entries.get_mut(entry_key) else {
                        return;
                    };
                    match entry.queue.iter_mut().find(|queued| {
                        queued.snapshot_key.as_deref() == Some(coalescing_key.as_str())
                    }) {
                        Some(queued) => {
                            queued.frame = frame.clone();
                            true
                        }
                        None => false,
                    }
                };
            if coalesced {
                self.coalesced_snapshots += 1;
                self.ensure_flush_timer(entry_key, window_ms);
                return;
            }
        }

        let mut dropped = 0u64;
        let mut overflow = false;
        let mut dropped_for_resync = 0usize;
        let mut start_resync = false;
        {
            let Some(entry) = self.entries.get_mut(entry_key) else {
                return;
            };
            if entry.queue.len() >= max_queued {
                match policy {
                    OverflowPolicy::Resync => {
                        dropped_for_resync = entry.queue.len();
                        entry.queue.clear();
                        overflow = true;
                        start_resync = true;
                    }
                    OverflowPolicy::DropNewest => {
                        dropped = 1;
                        overflow = true;
                    }
                    OverflowPolicy::DropOldest => {
                        let position = entry
                            .queue
                            .iter()
                            .position(|queued| queued.snapshot_key.is_none())
                            .unwrap_or(0);
                        entry.queue.remove(position);
                        dropped = 1;
                        overflow = true;
                    }
                }
            }
            if !(start_resync || (overflow && policy == OverflowPolicy::DropNewest)) {
                let snapshot_key = if kind == DeliveryKind::Snapshot {
                    Some(
                        entry
                            .rule
                            .clone()
                            .map(|rule| snapshot_key(Some(&rule), &frame))
                            .unwrap_or_else(|| "default".into()),
                    )
                } else {
                    None
                };
                entry.queue.push_back(QueuedFrame {
                    frame,
                    snapshot_key,
                });
            }
        }

        self.dropped_events += dropped + dropped_for_resync as u64;
        let depth: usize = self.entries.values().map(|entry| entry.queue.len()).sum();
        if depth > self.queue_high_water {
            self.queue_high_water = depth;
        }
        if overflow {
            self.overflow_count += 1;
            let (topic, sub_id) = self
                .entries
                .get(entry_key)
                .map(|entry| (entry.topic.clone(), entry.sub_id.clone()))
                .unwrap_or_default();
            let dropped_count = if policy == OverflowPolicy::Resync {
                dropped_for_resync
            } else {
                dropped as usize
            };
            let mut event = Map::new();
            event.insert("type".into(), Value::String("overflow".into()));
            event.insert("topic".into(), Value::String(topic));
            if let Some(sub_id) = sub_id {
                event.insert("subId".into(), Value::String(sub_id));
            }
            event.insert("dropped".into(), Value::from(dropped_count));
            event.insert("policy".into(), Value::String(policy.as_str().to_string()));
            self.emit_protocol(Value::Object(event));
        }
        if start_resync {
            self.start_resync(entry_key, ResyncReason::Overflow);
            return;
        }
        self.ensure_flush_timer(entry_key, window_ms);
    }

    fn ensure_flush_timer(&mut self, entry_key: &str, window_ms: u64) {
        let needs_timer = self
            .entries
            .get(entry_key)
            .map(|entry| entry.flush_timer.is_none() && !entry.queue.is_empty())
            .unwrap_or(false);
        if !needs_timer {
            return;
        }
        let timer = self.schedule(
            window_ms,
            TimerAction::EntryFlush {
                entry_key: entry_key.to_string(),
            },
        );
        if let Some(entry) = self.entries.get_mut(entry_key) {
            entry.flush_timer = Some(timer);
        }
    }

    fn flush_entry(&mut self, entry_key: &str) {
        let queue = {
            let timer = self
                .entries
                .get_mut(entry_key)
                .and_then(|entry| entry.flush_timer.take());
            self.cancel_timer(timer);
            let Some(entry) = self.entries.get_mut(entry_key) else {
                return;
            };
            std::mem::take(&mut entry.queue)
        };
        if queue.is_empty() {
            return;
        }
        let mut events = Vec::with_capacity(queue.len());
        for queued in queue {
            events.push(self.apply_event(entry_key, &queued.frame));
        }
        self.deliver_events(entry_key, events);
    }

    pub fn flush_all(&mut self) {
        let keys: Vec<String> = self.entries.keys().cloned().collect();
        for key in keys {
            self.flush_entry(&key);
        }
    }

    fn apply_event(&mut self, entry_key: &str, frame: &Frame) -> RealtimeEvent {
        let rejected = match self.entries.get_mut(entry_key) {
            Some(entry) => {
                let rule = entry.rule.clone();
                let mut slot = entry.state.borrow_mut();
                match &mut *slot {
                    ManagedState::Typed(rows) => {
                        let (handled, rejected) = rows.apply(frame);
                        if handled {
                            rejected
                        } else {
                            let state = rows.value();
                            let application = apply_rule_event_owned(state, rule.as_deref(), frame);
                            *slot = match rule.as_deref() {
                                Some(rule) => ManagedState::from_rule(rule, application.state),
                                None => ManagedState::Generic(application.state),
                            };
                            application.rejected
                        }
                    }
                    ManagedState::Generic(value) => {
                        let state = std::mem::take(value);
                        let application = apply_rule_event_owned(state, rule.as_deref(), frame);
                        *value = application.state;
                        application.rejected
                    }
                }
            }
            None => return RealtimeEvent::from_frame(frame),
        };
        if rejected > 0 {
            self.rejected_rows += rejected as u64;
            let topic = self
                .entries
                .get(entry_key)
                .map(|entry| entry.topic.clone())
                .unwrap_or_default();
            self.emit_protocol(json!({
                "type": "subscription-error",
                "topic": topic,
                "error": {
                    "category": "state",
                    "code": "STATE_INVALID",
                    "message": format!("{} rows rejected", rejected),
                }
            }));
        }
        self.applied_events += 1;
        self.sync_entry_state(entry_key);
        RealtimeEvent::from_frame(frame)
    }

    fn deliver_events(&mut self, entry_key: &str, mut events: Vec<RealtimeEvent>) {
        if events.is_empty() {
            return;
        }
        let (handle_ids, state) = {
            let Some(entry) = self.entries.get(entry_key) else {
                return;
            };
            (entry.handles.clone(), entry.state.borrow().value())
        };
        let batch = RealtimeBatch {
            events: events.clone(),
            state,
        };
        if let [handle_id] = handle_ids.as_slice() {
            if let Some(handle) = self.handles.get(handle_id) {
                for event in events.drain(..) {
                    handle.push_event(event);
                }
                handle.push_batch(batch);
            }
            return;
        }
        for handle_id in handle_ids {
            if let Some(handle) = self.handles.get(&handle_id) {
                for event in &events {
                    handle.push_event(event.clone());
                }
                handle.push_batch(batch.clone());
            }
        }
    }

    fn sync_entry_state(&mut self, entry_key: &str) {
        let (state, rule) = {
            let Some(entry) = self.entries.get(entry_key) else {
                return;
            };
            (entry.state.clone(), entry.rule.clone())
        };
        for handle_id in self.entry_handle_ids(entry_key) {
            if let Some(handle) = self.handles.get(&handle_id) {
                handle.set_state(Rc::clone(&state), rule.clone());
            }
        }
    }

    fn entry_handle_ids(&self, entry_key: &str) -> Vec<String> {
        self.entries
            .get(entry_key)
            .map(|entry| entry.handles.clone())
            .unwrap_or_default()
    }

    // ------------------------------------------------------------------
    // Recovery
    // ------------------------------------------------------------------

    fn start_bootstrap(&mut self, entry_key: &str, reason: &str) {
        if self.entries.get(entry_key).is_none() {
            return;
        }
        let derived = self.derive_params(entry_key);
        let (config, rule, already, epoch, topic, sub_id, key_params) = {
            let Some(entry) = self.entries.get(entry_key) else {
                return;
            };
            let Some(config) = entry.bootstrap.clone() else {
                return;
            };
            let Some(rule) = entry.rule.clone() else {
                return;
            };
            (
                config,
                rule,
                entry.bootstrapping || entry.resyncing,
                entry.bootstrap_epoch + 1,
                entry.topic.clone(),
                entry.sub_id.clone(),
                entry.key_params.clone(),
            )
        };
        if already {
            return;
        }
        if let Some(entry) = self.entries.get_mut(entry_key) {
            entry.bootstrapping = true;
            entry.bootstrap_epoch = epoch;
            entry.replay.clear();
        }
        let params = config.snapshot_params.clone().unwrap_or(derived);
        let operation_id = config
            .operation_id
            .clone()
            .or_else(|| rule.resync.operation_id.clone());
        let retries = config.retries.or(rule.resync.retry).unwrap_or(1);
        let context = SnapshotFetchContext {
            topic,
            sub_id,
            key_params,
            reason: reason.to_string(),
        };
        let mut attempt = 0;
        loop {
            match (config.fetch)(operation_id.as_deref(), &params, &context) {
                Ok(snapshot) => {
                    self.complete_bootstrap(entry_key, epoch, reason, operation_id, snapshot);
                    return;
                }
                Err(error) => {
                    if attempt < retries {
                        attempt += 1;
                        continue;
                    }
                    self.fail_bootstrap(entry_key, epoch, reason, error);
                    return;
                }
            }
        }
    }

    fn complete_bootstrap(
        &mut self,
        entry_key: &str,
        epoch: u64,
        reason: &str,
        operation_id: Option<String>,
        snapshot: Value,
    ) {
        let (rule, select, active) = {
            let Some(entry) = self.entries.get(entry_key) else {
                return;
            };
            let Some(rule) = entry.rule.clone() else {
                return;
            };
            let select = entry
                .bootstrap
                .as_ref()
                .and_then(|config| config.select.clone());
            (
                rule,
                select,
                entry.bootstrapping && entry.bootstrap_epoch == epoch,
            )
        };
        if !active {
            return;
        }
        let state = match select {
            Some(select) => seed_rule_state_selected(&rule, &select(snapshot)),
            None => seed_rule_state(&rule, &snapshot),
        };
        if let Some(entry) = self.entries.get_mut(entry_key) {
            let wrapped = match entry.rule.as_deref() {
                Some(rule) => ManagedState::from_rule(rule, state),
                None => ManagedState::Generic(state),
            };
            *entry.state.borrow_mut() = wrapped;
            entry.bootstrapping = false;
            entry.bootstrapped = true;
        }
        self.sync_entry_state(entry_key);

        let replay: Vec<Frame> = self
            .entries
            .get_mut(entry_key)
            .map(|entry| entry.replay.drain(..).collect())
            .unwrap_or_default();
        let replayed = replay.len();
        for frame in replay {
            let event = self.apply_event(entry_key, &frame);
            self.deliver_events(entry_key, vec![event]);
        }
        for handle_id in self.entry_handle_ids(entry_key) {
            if let Some(handle) = self.handles.get(&handle_id) {
                handle.mark_ready();
            }
        }
        self.emit_protocol(json!({
            "type": "bootstrap",
            "topic": self.entries.get(entry_key).map(|entry| entry.topic.clone()).unwrap_or_default(),
            "operationId": operation_id,
            "reason": reason,
            "replayed": replayed,
        }));
        let all_ready = self.entries.values().all(|entry| {
            entry.handles.is_empty()
                || (entry.ready
                    && !entry.bootstrapping
                    && (entry.bootstrap.is_none() || entry.bootstrapped))
        });
        if all_ready {
            self.reconnect_attempt = 0;
        }
    }

    fn fail_bootstrap(&mut self, entry_key: &str, epoch: u64, reason: &str, cause: RealtimeError) {
        let (active, bootstrapped, topic) = {
            let Some(entry) = self.entries.get(entry_key) else {
                return;
            };
            (
                entry.bootstrapping && entry.bootstrap_epoch == epoch,
                entry.bootstrapped,
                entry.topic.clone(),
            )
        };
        if !active {
            return;
        }
        if let Some(entry) = self.entries.get_mut(entry_key) {
            entry.bootstrapping = false;
        }
        let replay: Vec<Frame> = self
            .entries
            .get_mut(entry_key)
            .map(|entry| entry.replay.drain(..).collect())
            .unwrap_or_default();
        for frame in replay {
            let event = self.apply_event(entry_key, &frame);
            self.deliver_events(entry_key, vec![event]);
        }
        let error = RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed)
            .with_message(format!("initial snapshot fetch failed: {}", cause.message))
            .with_topic(topic.clone());
        self.emit_protocol(json!({
            "type": "bootstrap-failed",
            "topic": topic,
            "reason": reason,
            "error": error.to_value(),
        }));
        if !bootstrapped {
            self.fail_entry(entry_key, error);
        }
    }

    fn start_resync(&mut self, entry_key: &str, reason: ResyncReason) {
        let (rule, already) = {
            let Some(entry) = self.entries.get(entry_key) else {
                return;
            };
            (
                entry.rule.clone(),
                entry.resyncing || entry.awaiting_snapshot || entry.bootstrapping,
            )
        };
        let Some(rule) = rule else {
            return;
        };
        if already {
            return;
        }
        let strategy = rule.resync.strategy;

        if let Some(entry) = self.entries.get_mut(entry_key) {
            entry.resyncing = true;
            entry.awaiting_snapshot = strategy == ResyncStrategy::SnapshotThenReplay;
            entry.resync_reason = Some(reason);
            entry.replay.clear();
            entry.last_resync = None;
        }

        match strategy {
            ResyncStrategy::None | ResyncStrategy::Resubscribe => {
                if let Some(entry) = self.entries.get_mut(entry_key) {
                    entry.resyncing = false;
                }
                self.finish_resync(entry_key, reason, strategy.as_str(), 0, 0);
            }
            ResyncStrategy::ResetOnly => {
                if let Some(entry) = self.entries.get_mut(entry_key) {
                    *entry.state.borrow_mut() = ManagedState::empty_for(Some(&rule));
                    entry.resyncing = false;
                }
                self.sync_entry_state(entry_key);
                self.finish_resync(entry_key, reason, strategy.as_str(), 0, 0);
            }
            ResyncStrategy::SnapshotThenReplay => {
                // Completion happens when the next websocket snapshot arrives.
            }
            ResyncStrategy::RefetchThenReplay | ResyncStrategy::DropAndRefetch => {
                if strategy == ResyncStrategy::DropAndRefetch {
                    if let Some(entry) = self.entries.get_mut(entry_key) {
                        *entry.state.borrow_mut() = ManagedState::empty_for(Some(&rule));
                    }
                    self.sync_entry_state(entry_key);
                }
                let params = self.derive_params(entry_key);
                let (topic, sub_id) = self
                    .entries
                    .get(entry_key)
                    .map(|entry| (entry.topic.clone(), entry.sub_id.clone()))
                    .unwrap_or_default();
                self.snapshot_counter += 1;
                let seq = self.snapshot_counter;
                let timeout = rule
                    .resync
                    .snapshot_timeout_ms
                    .unwrap_or(self.config.snapshot_timeout_ms);
                let timer = self.schedule(
                    timeout,
                    TimerAction::SnapshotTimeout {
                        entry_key: entry_key.to_string(),
                        seq,
                    },
                );
                self.snapshot_request = Some(SnapshotRequestInternal {
                    seq,
                    entry_key: entry_key.to_string(),
                    params,
                    reason,
                    strategy,
                    operation_id: rule.resync.operation_id.clone(),
                    topic,
                    sub_id,
                    attempts: 0,
                    timer: Some(timer),
                });
            }
        }
    }

    /// Resolve the pending snapshot request. The caller supplies the REST or
    /// custom-provider payload; the rule's `replace` operation is applied, then
    /// journaled events are replayed in receive order.
    pub fn provide_snapshot(&mut self, data: Value) -> Result<(), RealtimeError> {
        let Some(request) = self.snapshot_request.take() else {
            return Err(
                RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed)
                    .with_message("no pending snapshot request"),
            );
        };
        self.cancel_timer(request.timer);
        let Some(entry) = self.entries.get(&request.entry_key) else {
            return Err(
                RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed)
                    .with_message("subscription closed before the snapshot arrived"),
            );
        };
        let Some(rule) = entry.rule.clone() else {
            return Err(
                RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed)
                    .with_message("subscription has no live rule"),
            );
        };
        let state = seed_rule_state(&rule, &data);
        if let Some(entry) = self.entries.get_mut(&request.entry_key) {
            *entry.state.borrow_mut() = ManagedState::from_rule(&rule, state);
            entry.resyncing = false;
            entry.awaiting_snapshot = false;
        }
        self.sync_entry_state(&request.entry_key);

        let replay: Vec<Frame> = {
            let Some(entry) = self.entries.get_mut(&request.entry_key) else {
                return Ok(());
            };
            entry.replay.drain(..).collect()
        };
        let replayed = replay.len();
        for frame in replay {
            let event = self.apply_event(&request.entry_key, &frame);
            self.deliver_events(&request.entry_key, vec![event]);
        }

        self.finish_resync(
            &request.entry_key,
            request.reason,
            request.strategy.as_str(),
            replayed,
            0,
        );
        Ok(())
    }

    fn is_snapshot_event(&self, entry_key: &str, frame: &Frame) -> bool {
        let Some(entry) = self.entries.get(entry_key) else {
            return false;
        };
        let Some(rule) = entry.rule.as_ref() else {
            return false;
        };
        let event = frame.get("event").and_then(Value::as_str);
        if delivery_kind(Some(rule), event) == DeliveryKind::Snapshot {
            return true;
        }
        rule.events.iter().any(|operation| {
            Some(operation.event.as_str()) == event && operation.op == ReducerOperation::Replace
        })
    }

    fn complete_snapshot_resync(&mut self, entry_key: &str, frame: Frame) {
        let event = self.apply_event(entry_key, &frame);
        self.deliver_events(entry_key, vec![event]);

        let replay: Vec<Frame> = {
            let Some(entry) = self.entries.get_mut(entry_key) else {
                return;
            };
            entry.replay.drain(..).collect()
        };
        let replayed = replay.len();
        for item in replay {
            let event = self.apply_event(entry_key, &item);
            self.deliver_events(entry_key, vec![event]);
        }

        let reason = self
            .entries
            .get(entry_key)
            .and_then(|entry| entry.resync_reason)
            .unwrap_or(ResyncReason::Reconnect);
        let strategy = self
            .entries
            .get(entry_key)
            .and_then(|entry| entry.rule.as_ref())
            .map(|rule| rule.resync.strategy.as_str())
            .unwrap_or("snapshot-then-replay");
        if let Some(entry) = self.entries.get_mut(entry_key) {
            entry.resyncing = false;
            entry.awaiting_snapshot = false;
        }
        self.finish_resync(entry_key, reason, strategy, replayed, 0);
    }

    fn finish_resync(
        &mut self,
        entry_key: &str,
        reason: ResyncReason,
        strategy: &str,
        replayed: usize,
        dropped: usize,
    ) {
        let topic = self
            .entries
            .get(entry_key)
            .map(|entry| entry.topic.clone())
            .unwrap_or_default();
        let event = json!({
            "type": "resync",
            "topic": topic,
            "reason": reason.as_str(),
            "strategy": strategy,
            "replayed": replayed,
            "dropped": dropped,
        });
        if let Some(entry) = self.entries.get_mut(entry_key) {
            entry.last_resync = Some(event.clone());
        }
        for handle_id in self.entry_handle_ids(entry_key) {
            if let Some(handle) = self.handles.get(&handle_id) {
                handle.push_resync(event.clone());
            }
        }
        self.emit_protocol(event);
    }

    fn derive_params(&self, entry_key: &str) -> Value {
        let Some(entry) = self.entries.get(entry_key) else {
            return Value::Object(Map::new());
        };
        let mut params = entry.params.as_object().cloned().unwrap_or_default();
        let Some(rule) = entry.rule.as_ref() else {
            return Value::Object(params);
        };
        for (name, source) in &rule.resync.params_from {
            let value = match source.as_str() {
                Some(path) if path.starts_with("state.") => {
                    let state = entry.state.borrow().value();
                    crate::realtime::canonical::get_path(&state, &path["state.".len()..])
                        .unwrap_or(Value::Null)
                }
                Some(path) if path.starts_with("params.") => crate::realtime::canonical::get_path(
                    &Value::Object(params.clone()),
                    &path["params.".len()..],
                )
                .unwrap_or(Value::Null),
                _ => source.clone(),
            };
            params.insert(name.clone(), value);
        }
        Value::Object(params)
    }

    // ------------------------------------------------------------------
    // Transport lifecycle
    // ------------------------------------------------------------------

    pub fn transport_close(&mut self, code: u16, reason: &str) {
        self.handle_transport_close(code, reason);
    }

    fn handle_transport_close(&mut self, code: u16, reason: &str) {
        if self.closed {
            return;
        }
        let reason = reason.to_string();
        self.state = SessionState::Reconnecting;
        self.last_close_code = Some(code);
        self.last_close_reason = Some(reason.clone());
        self.last_disconnected_at_ms = Some(self.clock.now_ms());
        for entry in self.entries.values_mut() {
            entry.ready = false;
            if entry.bootstrap.is_some() {
                entry.bootstrapping = false;
                entry.bootstrap_epoch += 1;
                entry.replay.clear();
            }
        }
        self.emit_protocol(json!({"type": "disconnect", "code": code, "reason": reason}));

        self.clear_pending_on_disconnect();

        if self.entries.is_empty() || self.reconnect_attempt >= self.config.max_reconnect_attempts {
            self.fail_reconnect();
            return;
        }

        let delay = if self.config.reconnect_delay_ms == 0 {
            0
        } else {
            let base = self
                .config
                .reconnect_delay_ms
                .saturating_mul(2u64.saturating_pow(self.reconnect_attempt.min(16)));
            base.min(30_000)
        };
        self.schedule(delay, TimerAction::Reconnect);
    }

    fn clear_pending_on_disconnect(&mut self) {
        let commands: Vec<PendingCommand> =
            std::mem::take(&mut self.pending).into_values().collect();
        for command in commands {
            self.cancel_timer(command.timer);
            match command.kind {
                PendingKind::UpdateParams => {
                    if let Some(entry_key) = command.entry_key {
                        let previous = self
                            .entries
                            .get_mut(&entry_key)
                            .and_then(|entry| entry.updating.take())
                            .map(|updating| updating.previous);
                        if let Some(previous) = previous {
                            if let Some(entry) = self.entries.get_mut(&entry_key) {
                                entry.params = previous.clone();
                            }
                            for handle_id in self.entry_handle_ids(&entry_key) {
                                if let Some(handle) = self.handles.get(&handle_id) {
                                    handle.set_params(previous.clone());
                                }
                            }
                        }
                    }
                }
                PendingKind::Auth => {
                    self.auth_state = AuthState::Anonymous;
                }
                _ => {}
            }
        }
    }

    fn reconnect(&mut self) {
        if self.closed {
            return;
        }
        self.reconnect_attempt += 1;
        self.generation += 1;
        self.reconnects += 1;
        self.state = SessionState::Open;
        self.last_connected_at_ms = Some(self.clock.now_ms());
        self.emit_protocol(json!({
            "type": "reconnect",
            "attempt": self.reconnect_attempt,
        }));

        // Auth-owned subscriptions are server-created and re-created after the
        // reconnect re-authenticates. Drop the stale read-only handles.
        self.system_subscriptions.clear();

        if self.token_provider.is_some() {
            self.auth_state = AuthState::Anonymous;
            self.auth_user_id = None;
            self.auth_token = None;
            let _ = self.authenticate_with_provider(AuthReason::Reconnect);
        } else if let Some(token) = self.auth_token.clone() {
            self.auth_state = AuthState::Authenticating;
            self.request_counter += 1;
            let local_key = format!("auth-local-{}", self.request_counter);
            let timer = self.schedule(
                self.config.command_timeout_ms,
                TimerAction::CommandTimeout {
                    request_id: local_key.clone(),
                },
            );
            self.pending.insert(
                local_key.clone(),
                PendingCommand {
                    kind: PendingKind::Auth,
                    request_id: local_key,
                    entry_key: None,
                    timer: Some(timer),
                    token: Some(token.clone()),
                    sent_at_ms: None,
                },
            );
            let mut frame = Map::new();
            frame.insert("type".into(), Value::String("auth".into()));
            frame.insert("token".into(), Value::String(token));
            self.send_frame(&frame);
        }

        let entry_keys: Vec<String> = self
            .entries
            .iter()
            .filter(|(_, entry)| !entry.handles.is_empty())
            .map(|(key, _)| key.clone())
            .collect();
        for entry_key in entry_keys {
            if let Some(entry) = self.entries.get_mut(&entry_key) {
                entry.ready = false;
                entry.sub_id = None;
                entry.pending_request_id = None;
            }
            self.send_subscribe(&entry_key);
        }

        self.emit_protocol(json!({
            "type": "reconnected",
            "attempt": self.reconnect_attempt,
            "generation": self.generation,
        }));
    }

    fn fail_reconnect(&mut self) {
        self.state = SessionState::Closed;
        self.emit_protocol(json!({
            "type": "reconnect-failed",
            "error": {
                "category": "transport",
                "code": "TRANSPORT_CLOSED",
                "message": "reconnect attempts exhausted",
            }
        }));
        let keys: Vec<String> = self.entries.keys().cloned().collect();
        for key in keys {
            self.close_entry(&key, "reconnect");
        }
    }

    fn ensure_open(&mut self) {
        if self.state == SessionState::Idle {
            self.state = SessionState::Open;
            self.last_connected_at_ms = Some(self.clock.now_ms());
        }
    }

    // ------------------------------------------------------------------
    // Commands and timers
    // ------------------------------------------------------------------

    fn resolve_rule(&self, topic: &str) -> Option<LiveRule> {
        if let Some(rule) = self
            .rules
            .values()
            .find(|rule| rule.topics.iter().any(|entry| entry == topic))
        {
            return Some(rule.clone());
        }
        self.rules
            .values()
            .find(|rule| {
                rule.topics
                    .iter()
                    .any(|template| crate::realtime::protocol::topic_matches(template, topic))
            })
            .cloned()
    }

    fn resolve_topic_meta(&self, topic: &str) -> Option<TopicMetadata> {
        let topics = self.topics.as_ref()?;
        if let Some(meta) = topics.get(topic) {
            return Some(*meta);
        }
        for (template, meta) in topics {
            if !template.contains(':') {
                continue;
            }
            let template_parts: Vec<&str> = template.split(':').collect();
            let topic_parts: Vec<&str> = topic.split(':').collect();
            if template_parts.len() != topic_parts.len() {
                continue;
            }
            if template_parts
                .iter()
                .zip(topic_parts.iter())
                .all(|(expected, actual)| {
                    *expected == "*"
                        || (expected.starts_with('{') && expected.ends_with('}'))
                        || expected == actual
                })
            {
                return Some(*meta);
            }
        }
        None
    }

    fn auth_required(&self, topic: &str, rule: Option<&LiveRule>) -> bool {
        match self.resolve_topic_meta(topic) {
            Some(meta) => {
                meta.auth == TopicAuth::Required
                    || (meta.auth != TopicAuth::None
                        && rule.map(LiveRule::requires_auth).unwrap_or(false))
            }
            None => rule.map(LiveRule::requires_auth).unwrap_or(false),
        }
    }

    fn send_subscribe(&mut self, entry_key: &str) {
        let (topic, params) = {
            let Some(entry) = self.entries.get(entry_key) else {
                return;
            };
            (entry.topic.clone(), entry.params.clone())
        };
        let request_id = self.next_request_id("subscribe");
        if let Some(entry) = self.entries.get_mut(entry_key) {
            entry.request_id = Some(request_id.clone());
            entry.pending_request_id = Some(request_id.clone());
            entry.ready = false;
        }
        let mut frame = Map::new();
        frame.insert("type".into(), Value::String("subscribe".into()));
        frame.insert("topic".into(), Value::String(topic));
        frame.insert("params".into(), params);
        self.send_command(
            frame,
            PendingKind::Subscribe,
            Some(entry_key.to_string()),
            Some(request_id),
        );
    }

    fn send_command(
        &mut self,
        mut frame: Frame,
        kind: PendingKind,
        entry_key: Option<String>,
        request_id: Option<String>,
    ) -> String {
        let request_id = request_id.unwrap_or_else(|| self.next_request_id(kind.as_str()));
        frame.insert("requestId".into(), Value::String(request_id.clone()));
        let timer = self.schedule(
            self.config.command_timeout_ms,
            TimerAction::CommandTimeout {
                request_id: request_id.clone(),
            },
        );
        self.pending.insert(
            request_id.clone(),
            PendingCommand {
                kind,
                request_id: request_id.clone(),
                entry_key,
                timer: Some(timer),
                token: None,
                sent_at_ms: None,
            },
        );
        self.send_frame(&frame);
        request_id
    }

    fn send_frame(&mut self, frame: &Frame) {
        let text = match serde_json::to_string(&Value::Object(frame.clone())) {
            Ok(text) => text,
            Err(error) => {
                self.emit_protocol(json!({
                    "type": "malformed",
                    "error": {
                        "category": "transport",
                        "code": "TRANSPORT_SEND_FAILED",
                        "message": error.to_string(),
                    }
                }));
                return;
            }
        };
        if let Err(error) = self.transport.send(&text) {
            self.emit_protocol(json!({
                "type": "malformed",
                "error": {
                    "category": "transport",
                    "code": "TRANSPORT_SEND_FAILED",
                    "message": error.message,
                }
            }));
        }
    }

    fn next_request_id(&mut self, kind: &str) -> String {
        self.request_counter += 1;
        format!("{kind}-{}", self.request_counter)
    }

    fn take_pending_of(
        &mut self,
        request_id: Option<&str>,
        kind: PendingKind,
    ) -> Option<PendingCommand> {
        let request_id = request_id?;
        let matches = self
            .pending
            .get(request_id)
            .map(|command| command.kind == kind)
            .unwrap_or(false);
        if !matches {
            return None;
        }
        let command = self.pending.remove(request_id)?;
        self.cancel_timer(command.timer);
        Some(command)
    }

    fn take_pending_any(&mut self, request_id: Option<&str>) -> Option<PendingCommand> {
        let request_id = request_id?;
        let command = self.pending.remove(request_id)?;
        self.cancel_timer(command.timer);
        Some(command)
    }

    fn find_entry_key(&self, topic: &str, params: &Value) -> Option<String> {
        let target = canonical_json(&normalize_object(params.clone()));
        self.entries
            .iter()
            .find(|(_, entry)| entry.topic == topic && canonical_json(&entry.params) == target)
            .map(|(key, _)| key.clone())
    }

    fn fail_entry(&mut self, entry_key: &str, error: RealtimeError) {
        let timer = self
            .entries
            .get_mut(entry_key)
            .and_then(|entry| entry.flush_timer.take());
        self.cancel_timer(timer);
        if let Some(entry) = self.entries.get_mut(entry_key) {
            entry.error = Some(error.clone());
            entry.pending_request_id = None;
            entry.ready = false;
        }
        for handle_id in self.entry_handle_ids(entry_key) {
            if let Some(handle) = self.handles.get(&handle_id) {
                handle.mark_error(error.clone());
            }
        }
    }

    fn close_entry(&mut self, entry_key: &str, reason: &str) {
        let Some(mut entry) = self.entries.remove(entry_key) else {
            return;
        };
        self.cancel_timer(entry.flush_timer.take());
        for handle_id in entry.handles.drain(..) {
            if let Some(handle) = self.handles.get(&handle_id) {
                handle.mark_closed(reason);
            }
        }
    }

    // ------------------------------------------------------------------
    // Clock and timers
    // ------------------------------------------------------------------

    fn schedule(&mut self, delay_ms: u64, action: TimerAction) -> u64 {
        self.timer_counter += 1;
        let id = self.timer_counter;
        let at_ms = self.clock.now_ms().saturating_add(delay_ms);
        self.timers.push(Timer {
            id,
            at_ms,
            seq: id,
            action,
            cancelled: false,
        });
        id
    }

    fn cancel_timer(&mut self, id: Option<u64>) {
        let Some(id) = id else {
            return;
        };
        if let Some(timer) = self.timers.iter_mut().find(|timer| timer.id == id) {
            timer.cancelled = true;
        }
    }

    /// Advance the injected clock and run every timer whose deadline is reached.
    pub fn advance_time(&mut self, ms: u64) {
        let now = self.clock.advance_ms(ms);
        loop {
            let next = self
                .timers
                .iter()
                .enumerate()
                .filter(|(_, timer)| !timer.cancelled && timer.at_ms <= now)
                .min_by_key(|(_, timer)| (timer.at_ms, timer.seq))
                .map(|(index, _)| index);
            let Some(index) = next else {
                break;
            };
            let timer = self.timers.remove(index);
            if timer.cancelled {
                continue;
            }
            self.run_timer(timer.action);
            if self.closed {
                break;
            }
        }
        self.timers.retain(|timer| !timer.cancelled);
    }

    fn run_timer(&mut self, action: TimerAction) {
        match action {
            TimerAction::CommandTimeout { request_id } => {
                let Some(command) = self.pending.remove(&request_id) else {
                    return;
                };
                self.cancel_timer(command.timer);
                let (topic, sub_id) = command
                    .entry_key
                    .as_ref()
                    .and_then(|key| self.entries.get(key))
                    .map(|entry| (Some(entry.topic.clone()), entry.sub_id.clone()))
                    .unwrap_or((None, None));
                let error = RealtimeError::timeout(
                    &command.request_id,
                    topic.as_deref(),
                    sub_id.as_deref(),
                );
                match command.kind {
                    PendingKind::Subscribe => {
                        if let Some(entry_key) = command.entry_key {
                            self.fail_entry(&entry_key, error);
                        }
                    }
                    PendingKind::UpdateParams => {
                        if let Some(entry_key) = command.entry_key {
                            let previous = self
                                .entries
                                .get_mut(&entry_key)
                                .and_then(|entry| entry.updating.take())
                                .map(|updating| updating.previous);
                            if let Some(previous) = previous {
                                if let Some(entry) = self.entries.get_mut(&entry_key) {
                                    entry.params = previous.clone();
                                }
                                for handle_id in self.entry_handle_ids(&entry_key) {
                                    if let Some(handle) = self.handles.get(&handle_id) {
                                        handle.set_params(previous.clone());
                                    }
                                }
                            }
                            self.emit_protocol(json!({
                                "type": "subscription-error",
                                "topic": topic,
                                "error": error.to_value(),
                            }));
                        }
                    }
                    PendingKind::Auth => {
                        self.auth_state = AuthState::Anonymous;
                        self.auth_user_id = None;
                        self.auth_token = None;
                        self.emit_protocol(json!({
                            "type": "subscription-error",
                            "error": error.to_value(),
                        }));
                    }
                    PendingKind::Deauth => {
                        self.auth_state = AuthState::Authenticated;
                    }
                    PendingKind::Ping => {
                        self.liveness_state = LivenessState::Stalled;
                    }
                    PendingKind::Unsubscribe | PendingKind::UpdateSource => {
                        self.emit_protocol(json!({
                            "type": "subscription-error",
                            "error": error.to_value(),
                        }));
                    }
                }
            }
            TimerAction::EntryFlush { entry_key } => {
                self.flush_entry(&entry_key);
            }
            TimerAction::Reconnect => {
                self.reconnect();
            }
            TimerAction::SnapshotTimeout { entry_key, seq } => {
                let matches = self
                    .snapshot_request
                    .as_ref()
                    .map(|request| request.seq == seq && request.entry_key == entry_key)
                    .unwrap_or(false);
                if !matches {
                    return;
                }
                let (attempts, retry, timeout) = {
                    let rule_retry = self
                        .entries
                        .get(&entry_key)
                        .and_then(|entry| entry.rule.as_ref())
                        .and_then(|rule| rule.resync.retry)
                        .unwrap_or(1);
                    let timeout = self
                        .entries
                        .get(&entry_key)
                        .and_then(|entry| entry.rule.as_ref())
                        .and_then(|rule| rule.resync.snapshot_timeout_ms)
                        .unwrap_or(self.config.snapshot_timeout_ms);
                    let attempts = self
                        .snapshot_request
                        .as_ref()
                        .map(|request| request.attempts)
                        .unwrap_or(0);
                    (attempts, rule_retry, timeout)
                };
                if attempts < retry {
                    if let Some(request) = self.snapshot_request.as_mut() {
                        request.attempts += 1;
                    }
                    let timer = self.schedule(
                        timeout,
                        TimerAction::SnapshotTimeout {
                            entry_key: entry_key.clone(),
                            seq,
                        },
                    );
                    if let Some(request) = self.snapshot_request.as_mut() {
                        request.timer = Some(timer);
                    }
                    return;
                }
                let request = self.snapshot_request.take();
                let topic = request
                    .as_ref()
                    .map(|request| request.topic.clone())
                    .unwrap_or_default();
                let error = RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed)
                    .with_message("snapshot timed out")
                    .retryable(true)
                    .with_topic(topic.clone());
                if let Some(entry) = self.entries.get_mut(&entry_key) {
                    entry.resyncing = false;
                    entry.awaiting_snapshot = false;
                    entry.error = Some(error.clone());
                }
                self.emit_protocol(json!({
                    "type": "resync-failed",
                    "topic": topic,
                    "error": error.to_value(),
                }));
            }
        }
    }

    // ------------------------------------------------------------------
    // Diagnostics
    // ------------------------------------------------------------------

    pub fn diagnostics(&self) -> Diagnostics {
        let queue_depth: usize = self.entries.values().map(|entry| entry.queue.len()).sum();
        let active_subscriptions = self
            .entries
            .values()
            .filter(|entry| entry.sub_id.is_some() && entry.ready)
            .count();
        let pending_subscribes = self
            .pending
            .values()
            .filter(|command| command.kind == PendingKind::Subscribe)
            .count();
        let pending_updates = self
            .pending
            .values()
            .filter(|command| command.kind == PendingKind::UpdateParams)
            .count();
        let last_resync = self
            .entries
            .values()
            .filter_map(|entry| entry.last_resync.clone())
            .next_back();
        let rules = self
            .rule_order
            .iter()
            .filter(|id| self.rules.contains_key(*id))
            .cloned()
            .collect();

        Diagnostics {
            state: self.state.as_str().to_string(),
            generation: self.generation,
            protocol_version: self.protocol_version.clone(),
            protocol_fingerprint: self.protocol_fingerprint.clone(),
            protocol_fingerprint_algorithm: "sha256".to_string(),
            auth_state: self.auth_state.as_str().to_string(),
            auth_user_id: self.auth_user_id.clone(),
            auth_generation: self.auth_generation,
            desired_subscriptions: self.entries.len(),
            active_subscriptions,
            pending_commands: self.pending.len(),
            pending_subscribes,
            pending_updates,
            reconnect_attempt: self.reconnect_attempt,
            reconnects: self.reconnects,
            last_close_code: self.last_close_code,
            last_close_reason: self.last_close_reason.clone(),
            last_connected_at_ms: self.last_connected_at_ms,
            last_disconnected_at_ms: self.last_disconnected_at_ms,
            queue_depth,
            queue_high_water: self.queue_high_water,
            queue_bytes: 0,
            dropped_events: self.dropped_events,
            overflow_count: self.overflow_count,
            rejected_window_frames: self.rejected_window_frames,
            rejected_rows: self.rejected_rows,
            last_pong_rtt_ms: self.last_pong_rtt_ms,
            last_pong_at_ms: self.last_pong_at_ms,
            last_server_timestamp_ms: self.last_server_timestamp_ms,
            liveness_state: self.liveness_state.as_str().to_string(),
            resync: last_resync,
            batch: BatchDiagnostics {
                queued: queue_depth,
                applied: self.applied_events,
                coalesced: self.coalesced_snapshots,
                max_depth: self.queue_high_water,
            },
            parser_errors: self.parser_errors,
            protocol_events: self.protocol_event_total as usize,
            slow_handlers: BTreeMap::new(),
            rules,
        }
    }

    fn emit_protocol(&mut self, event: Value) {
        self.protocol_event_total += 1;
        self.protocol_events.push(event);
    }
}

// ---------------------------------------------------------------------------
// Free helpers
// ---------------------------------------------------------------------------

fn normalize_object(value: Value) -> Value {
    if value.is_object() {
        value
    } else {
        Value::Object(Map::new())
    }
}

/// Approximate serialized JSON size without allocating a second copy.
fn estimated_json_bytes(value: &Value) -> usize {
    let mut total = 0usize;
    let mut stack = vec![value];
    while let Some(node) = stack.pop() {
        match node {
            Value::String(text) => {
                total = total.saturating_add(text.len().saturating_add(2));
            }
            Value::Array(items) => {
                total = total.saturating_add(2 + items.len().saturating_sub(1));
                stack.extend(items.iter());
            }
            Value::Object(map) => {
                total = total.saturating_add(2 + map.len().saturating_sub(1));
                for (key, child) in map {
                    total = total.saturating_add(key.len().saturating_add(3));
                    stack.push(child);
                }
            }
            other => {
                total = total.saturating_add(other.to_string().len());
            }
        }
    }
    total
}

fn exceeds_depth(value: &Value, limit: usize) -> bool {
    let mut stack = vec![(value, 0usize)];
    while let Some((node, depth)) = stack.pop() {
        if depth > limit {
            return true;
        }
        match node {
            Value::Array(items) => {
                for item in items {
                    stack.push((item, depth + 1));
                }
            }
            Value::Object(map) => {
                for child in map.values() {
                    stack.push((child, depth + 1));
                }
            }
            _ => {}
        }
    }
    false
}

/// Depth check before parsing, so very deep text cannot trip the JSON parser's
/// own recursion limit and get misreported as malformed.
fn exceeds_text_depth(text: &str, limit: usize) -> bool {
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for byte in text.bytes() {
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            continue;
        }
        match byte {
            b'"' => in_string = true,
            b'{' | b'[' => {
                depth += 1;
                if depth > limit {
                    return true;
                }
            }
            b'}' | b']' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    false
}

fn logical_key(topic: &str, key_params: &Value) -> String {
    format!("{topic}\u{0}{}", canonical_json(key_params))
}

fn string_field(frame: &Frame, field: &str) -> Option<String> {
    frame
        .get(field)
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
}

fn accepts_frame(entry: &Entry, frame: &Frame) -> bool {
    let Some(topic) = frame.get("topic").and_then(Value::as_str) else {
        return false;
    };
    let frame_window_id = window_id_of(frame);
    let frame_end_cursor = end_cursor_of(frame);
    let topic_match = entry.routing_topics.contains(topic);

    if !topic_match {
        let Some(window_id) = frame_window_id else {
            return false;
        };
        let Some(window) = entry
            .windows
            .values()
            .find(|window| window.window_id == window_id)
        else {
            return false;
        };
        if let (Some(frame_cursor), Some(window_cursor)) =
            (frame_end_cursor, window.end_cursor.as_deref())
        {
            if frame_cursor != window_cursor {
                return false;
            }
        }
        return true;
    }

    let Some(window_id) = frame_window_id else {
        return true;
    };
    if entry.windows.is_empty() {
        return true;
    }
    let Some(window) = entry
        .windows
        .values()
        .find(|window| window.window_id == window_id)
    else {
        return false;
    };
    if let (Some(frame_cursor), Some(window_cursor)) =
        (frame_end_cursor, window.end_cursor.as_deref())
    {
        if frame_cursor != window_cursor {
            return false;
        }
    }
    true
}

fn error_from_frame(
    frame: &Frame,
    command: Option<&PendingCommand>,
    entry: Option<&Entry>,
    active_subscription: bool,
) -> RealtimeError {
    let reason = frame
        .get("reason")
        .and_then(Value::as_str)
        .map(str::to_string);
    let code = map_reason(reason.as_deref());
    let category = if active_subscription
        || command
            .map(|command| command.kind == PendingKind::Subscribe)
            .unwrap_or(false)
    {
        ErrorCategory::Subscription
    } else if command
        .map(|command| matches!(command.kind, PendingKind::Auth | PendingKind::Deauth))
        .unwrap_or(false)
    {
        ErrorCategory::Auth
    } else {
        ErrorCategory::Lifecycle
    };
    let message = frame
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or_else(|| code.as_str());
    let mut error = RealtimeError::new(category, code)
        .with_message(message)
        .retryable(is_cursor_reason(reason.as_deref()))
        .with_reason(reason);
    if let Some(command) = command {
        error.request_id = Some(command.request_id.clone());
    }
    if let Some(entry) = entry {
        error.sub_id = entry.sub_id.clone();
        error.topic = Some(entry.topic.clone());
        error.params = Some(entry.params.clone());
    } else {
        if let Some(sub_id) = frame.get("subId").and_then(Value::as_str) {
            error.sub_id = Some(sub_id.to_string());
        }
        if let Some(topic) = frame.get("topic").and_then(Value::as_str) {
            error.topic = Some(topic.to_string());
        }
        if let Some(params) = frame.get("params") {
            error.params = Some(params.clone());
        }
    }
    error
}

fn compute_fingerprint<'a>(
    rules: impl Iterator<Item = &'a LiveRule>,
    topics: Option<&BTreeMap<String, TopicMetadata>>,
    protocol_version: &str,
) -> String {
    let mut registry = Map::new();
    registry.insert(
        "protocol".into(),
        json!({"name": "opendex-realtime", "version": protocol_version}),
    );
    let topic_names: Vec<Value> = topics
        .map(|topics| {
            topics
                .iter()
                .map(|(name, meta)| {
                    json!({
                        "name": name,
                        "auth": meta.auth.as_str(),
                        "authOwned": meta.auth_owned,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    registry.insert("topics".into(), Value::Array(topic_names));

    let mut events = BTreeSet::new();
    let mut rules_value = Vec::new();
    for rule in rules {
        for operation in &rule.events {
            events.insert(operation.event.clone());
        }
        rules_value.push(sort_value(
            &serde_json::to_value(rule).unwrap_or(Value::Null),
        ));
    }
    registry.insert(
        "events".into(),
        Value::Array(events.into_iter().map(Value::String).collect()),
    );
    registry.insert(
        "controlMessages".into(),
        json!([
            "auth",
            "unauth",
            "subscribe",
            "unsubscribe",
            "update_params",
            "ping",
            "auth_success",
            "auth_error",
            "unauth_success",
            "subscribed",
            "unsubscribed",
            "params_updated",
            "pong",
            "error"
        ]),
    );
    registry.insert("liveRules".into(), Value::Array(rules_value));

    sha256_hex(canonical_json(&Value::Object(registry)).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::realtime::transport::FakeTransport;
    use serde_json::json;

    fn session() -> (RealtimeSession, FakeTransport) {
        let transport = FakeTransport::new();
        let handle = transport.clone();
        let options = SessionOptions::with_manual_clock(Box::new(transport), ManualClock::new())
            .with_topics(BTreeMap::from([(
                "peg-prices".to_string(),
                TopicMetadata {
                    auth: TopicAuth::None,
                    auth_owned: false,
                },
            )]));
        (RealtimeSession::new(options).unwrap(), handle)
    }

    #[test]
    fn subscribes_and_delivers() {
        let (mut session, transport) = session();
        let handle = session.subscribe("peg-prices");
        let sent = transport.sent_frames();
        assert_eq!(sent[0]["type"], "subscribe");
        let request_id = sent[0]["requestId"].as_str().unwrap().to_string();
        session.receive(json!({
            "type": "subscribed",
            "topic": "peg-prices",
            "subId": "s1",
            "requestId": request_id,
        }));
        assert_eq!(handle.status(), SubscriptionStatus::Ready);
        session.receive(json!({
            "type": "PEG_PRICES",
            "topic": "peg-prices",
            "event": "PEG_PRICES",
            "data": {"prices": {"SOL": "1"}},
        }));
        let event = handle.next_event().unwrap();
        assert_eq!(event.event.as_deref(), Some("PEG_PRICES"));
        assert_eq!(event.data["prices"]["SOL"], "1");
    }

    #[test]
    fn request_ids_are_unique_and_correlated() {
        let (mut session, transport) = session();
        let _a = session.subscribe("peg-prices");
        let _b = session.subscribe("peg-prices");
        let sent = transport.sent_frames();
        assert_eq!(sent.len(), 1);
        let request_id = sent[0]["requestId"].as_str().unwrap().to_string();
        session.receive(json!({
            "type": "subscribed",
            "topic": "peg-prices",
            "subId": "s1",
            "requestId": request_id,
        }));
        assert_eq!(session.diagnostics().active_subscriptions, 1);
    }
}
