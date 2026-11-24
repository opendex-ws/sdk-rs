//! Declarative live-rule IR and reducer primitives.
//!
//! The types mirror `docs/live-rule-ir.md` and the TypeScript / Python reference
//! runtimes. The reducer is pure: it takes the previous state, the rule, and one
//! broadcast frame, and returns the next state plus a rejected-row count.

use crate::realtime::canonical::{
    canonical_json, compare_code_points, empty_state, get_path, get_path_in_frame, is_plain_object,
    render_key, sort_value,
};
use crate::realtime::protocol::{topic_matches, Frame};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StateKind {
    #[default]
    None,
    Single,
    Collection,
    Log,
    Timeseries,
    Page,
    Pages,
    Counter,
}

impl StateKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Single => "single",
            Self::Collection => "collection",
            Self::Log => "log",
            Self::Timeseries => "timeseries",
            Self::Page => "page",
            Self::Pages => "pages",
            Self::Counter => "counter",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeliveryKind {
    #[default]
    Ordered,
    Snapshot,
    Immediate,
}

impl DeliveryKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ordered => "ordered",
            Self::Snapshot => "snapshot",
            Self::Immediate => "immediate",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OverflowPolicy {
    #[default]
    DropOldest,
    DropNewest,
    Resync,
}

impl OverflowPolicy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DropOldest => "drop-oldest",
            Self::DropNewest => "drop-newest",
            Self::Resync => "resync",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ResyncStrategy {
    None,
    #[default]
    Resubscribe,
    SnapshotThenReplay,
    RefetchThenReplay,
    DropAndRefetch,
    ResetOnly,
}

impl ResyncStrategy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Resubscribe => "resubscribe",
            Self::SnapshotThenReplay => "snapshot-then-replay",
            Self::RefetchThenReplay => "refetch-then-replay",
            Self::DropAndRefetch => "drop-and-refetch",
            Self::ResetOnly => "reset-only",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ResyncReason {
    Reconnect,
    Auth,
    Overflow,
    CursorError,
    Manual,
    Visibility,
}

impl ResyncReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Reconnect => "reconnect",
            Self::Auth => "auth",
            Self::Overflow => "overflow",
            Self::CursorError => "cursor-error",
            Self::Manual => "manual",
            Self::Visibility => "visibility",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleAuth {
    Required,
    Optional,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OnMissing {
    Ignore,
    Insert,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ReducerOperation {
    Replace,
    Upsert,
    Insert,
    Remove,
    Patch,
    Append,
    Prepend,
    UpsertAt,
    Cursor,
    Increment,
    Reset,
}

impl ReducerOperation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Replace => "replace",
            Self::Upsert => "upsert",
            Self::Insert => "insert",
            Self::Remove => "remove",
            Self::Patch => "patch",
            Self::Append => "append",
            Self::Prepend => "prepend",
            Self::UpsertAt => "upsertAt",
            Self::Cursor => "cursor",
            Self::Increment => "increment",
            Self::Reset => "reset",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventDelivery {
    pub kind: DeliveryKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleDelivery {
    #[serde(default)]
    pub default: DeliveryKind,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub events: BTreeMap<String, EventDelivery>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub batch_window_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_queued_events: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_queued_bytes: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overflow: Option<OverflowPolicy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_replay_events: Option<usize>,
}

impl Default for RuleDelivery {
    fn default() -> Self {
        Self {
            default: DeliveryKind::Ordered,
            events: BTreeMap::new(),
            batch_window_ms: None,
            max_queued_events: None,
            max_queued_bytes: None,
            overflow: None,
            max_replay_events: None,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleState {
    #[serde(default)]
    pub kind: StateKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rows: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cap: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev_cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_pages: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_missing: Option<OnMissing>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleOperation {
    pub event: String,
    pub op: ReducerOperation,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rows: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev_cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_missing: Option<OnMissing>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dedupe: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleResync {
    #[serde(default)]
    pub strategy: ResyncStrategy,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot_select: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params_from: BTreeMap<String, Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reset_on: Vec<ResyncReason>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot_timeout_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry: Option<u32>,
}

impl Default for RuleResync {
    fn default() -> Self {
        Self {
            strategy: ResyncStrategy::Resubscribe,
            operation_id: None,
            snapshot_select: None,
            params_from: BTreeMap::new(),
            reset_on: Vec::new(),
            snapshot_timeout_ms: None,
            retry: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveRule {
    pub id: String,
    #[serde(default = "default_rule_version")]
    pub version: u32,
    pub topics: Vec<String>,
    #[serde(default)]
    pub identity: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params_schema: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth: Option<RuleAuth>,
    #[serde(default)]
    pub delivery: RuleDelivery,
    #[serde(default)]
    pub state: RuleState,
    #[serde(default)]
    pub events: Vec<RuleOperation>,
    #[serde(default)]
    pub resync: RuleResync,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagnostics: Option<Value>,
}

fn default_rule_version() -> u32 {
    1
}

impl LiveRule {
    pub fn requires_auth(&self) -> bool {
        self.auth == Some(RuleAuth::Required)
    }
}

/// A registry of rules resolved by topic id or topic template.
#[derive(Debug, Clone, Default)]
pub struct RuleRegistry {
    rules: Vec<LiveRule>,
}

impl RuleRegistry {
    /// Build a registry, rejecting duplicate rule ids.
    pub fn new(rules: impl IntoIterator<Item = LiveRule>) -> Result<Self, String> {
        let mut registry = Self::default();
        for rule in rules {
            registry.register(rule)?;
        }
        Ok(registry)
    }

    pub fn register(&mut self, rule: LiveRule) -> Result<(), String> {
        if self.rules.iter().any(|candidate| candidate.id == rule.id) {
            return Err(format!("duplicate live rule id {}", rule.id));
        }
        self.rules.push(rule);
        Ok(())
    }

    pub fn all(&self) -> &[LiveRule] {
        &self.rules
    }

    pub fn ids(&self) -> Vec<String> {
        self.rules.iter().map(|rule| rule.id.clone()).collect()
    }

    /// Resolve a topic by exact id first, then by template.
    pub fn resolve(&self, topic: &str) -> Option<LiveRule> {
        if let Some(rule) = self
            .rules
            .iter()
            .find(|rule| rule.topics.iter().any(|entry| entry == topic))
        {
            return Some(rule.clone());
        }
        self.rules
            .iter()
            .find(|rule| {
                rule.topics
                    .iter()
                    .any(|template| topic_matches(template, topic))
            })
            .cloned()
    }
}

pub fn delivery_kind(rule: Option<&LiveRule>, event: Option<&str>) -> DeliveryKind {
    let Some(rule) = rule else {
        return DeliveryKind::Ordered;
    };
    if let Some(event) = event {
        if let Some(configured) = rule.delivery.events.get(event) {
            return configured.kind;
        }
    }
    rule.delivery.default
}

/// Resolve the coalescing key for a `snapshot` delivery.
pub fn snapshot_key(rule: Option<&LiveRule>, frame: &Frame) -> String {
    let Some(rule) = rule else {
        return "default".into();
    };
    let Some(event) = frame.get("event").and_then(Value::as_str) else {
        return "default".into();
    };
    let Some(configured) = rule
        .delivery
        .events
        .get(event)
        .and_then(|d| d.key.as_deref())
    else {
        return "default".into();
    };
    match configured {
        "window" => frame
            .get("meta")
            .and_then(Value::as_object)
            .and_then(|meta| meta.get("windowId"))
            .and_then(Value::as_str)
            .unwrap_or("default")
            .to_string(),
        "state" => "state".into(),
        other => other.to_string(),
    }
}

/// Compute a row key. The default template is `id`.
pub fn row_key(
    row: &Value,
    rule: Option<&LiveRule>,
    override_template: Option<&str>,
) -> Option<String> {
    let template = override_template
        .or_else(|| rule.and_then(|rule| rule.state.key.as_deref()))
        .unwrap_or("id");
    render_key(template, row)
}

#[derive(Debug, Clone, PartialEq)]
pub struct RuleApplication {
    pub state: Value,
    pub rejected: usize,
}

/// Apply every operation configured for the frame's event, in array order.
///
/// This compatibility form clones the incoming state. Hot paths should call
/// [`apply_rule_event_owned`] so an event with no matching operation does not
/// copy a large page.
pub fn apply_rule_event(state: &Value, rule: Option<&LiveRule>, frame: &Frame) -> RuleApplication {
    apply_rule_event_owned(state.clone(), rule, frame)
}

/// Apply every operation configured for the frame's event, taking ownership of
/// the current state. If the event has no configured operation, the original
/// allocation is returned unchanged.
pub fn apply_rule_event_owned(
    state: Value,
    rule: Option<&LiveRule>,
    frame: &Frame,
) -> RuleApplication {
    let Some(rule) = rule else {
        return RuleApplication { state, rejected: 0 };
    };
    if rule.state.kind == StateKind::None {
        return RuleApplication { state, rejected: 0 };
    }
    let event = frame.get("event").and_then(Value::as_str);
    let matching: Vec<_> = rule
        .events
        .iter()
        .filter(|operation| Some(operation.event.as_str()) == event)
        .collect();
    if matching.is_empty() {
        return RuleApplication { state, rejected: 0 };
    }

    let mut current = state;
    let mut rejected = 0;
    for operation in matching {
        let application = apply_operation_owned(current, rule, frame, operation);
        current = application.state;
        rejected += application.rejected;
    }
    RuleApplication {
        state: current,
        rejected,
    }
}

/// Apply exactly one operation. Snapshot resync uses this to apply the rule's
/// `replace` operation without running other operations for the same event.
pub fn apply_rule_operation(
    state: &Value,
    rule: &LiveRule,
    frame: &Frame,
    operation: &RuleOperation,
) -> RuleApplication {
    apply_operation(state, rule, &Value::Object(frame.clone()), operation)
}

/// Seed reducer state from a REST snapshot. Bootstrap and refetch use this so
/// every state kind can be seeded, including rules that only declare
/// `prepend` or `upsertAt` operations.
pub fn seed_rule_state(rule: &LiveRule, snapshot: &Value) -> Value {
    let selected = rule
        .resync
        .snapshot_select
        .as_deref()
        .and_then(|path| get_path(snapshot, path))
        .unwrap_or_else(|| snapshot.clone());
    seed_rule_state_selected(rule, &selected)
}

/// Seed reducer state from a value already mapped to the WebSocket data shape.
pub fn seed_rule_state_selected(rule: &LiveRule, selected: &Value) -> Value {
    let operation = rule
        .events
        .iter()
        .find(|operation| operation.op == ReducerOperation::Replace)
        .or_else(|| {
            rule.events.iter().find(|operation| {
                matches!(
                    operation.op,
                    ReducerOperation::Prepend
                        | ReducerOperation::Append
                        | ReducerOperation::UpsertAt
                        | ReducerOperation::Upsert
                        | ReducerOperation::Insert
                )
            })
        });
    let Some(operation) = operation else {
        return empty_state(Some(rule.state.kind.as_str()));
    };
    let mut frame = Map::new();
    frame.insert("event".into(), Value::String(operation.event.clone()));
    frame.insert("data".into(), selected.clone());
    apply_rule_operation(
        &empty_state(Some(rule.state.kind.as_str())),
        rule,
        &frame,
        operation,
    )
    .state
}

fn upsert_rows(
    rows: &mut Vec<Value>,
    incoming: &[Value],
    rule: &LiveRule,
    operation: &RuleOperation,
) -> usize {
    let mut index: HashMap<String, usize> = HashMap::with_capacity(rows.len());
    for (position, row) in rows.iter().enumerate() {
        if let Some(key) = row_key(row, Some(rule), operation.key.as_deref()) {
            index.entry(key).or_insert(position);
        }
    }
    let mut pending: Vec<Value> = Vec::with_capacity(incoming.len());
    let mut pending_index: HashMap<String, usize> = HashMap::with_capacity(incoming.len());
    let mut rejected = 0usize;
    for row in incoming {
        let Some(key) = row_key(row, Some(rule), operation.key.as_deref()) else {
            rejected += 1;
            continue;
        };
        if let Some(position) = index.get(&key).copied() {
            rows[position] = row.clone();
            continue;
        }
        if let Some(position) = pending_index.get(&key).copied() {
            pending[position] = row.clone();
            continue;
        }
        pending_index.insert(key, pending.len());
        pending.push(row.clone());
    }
    if !pending.is_empty() {
        pending.reverse();
        pending.extend(rows.drain(..));
        *rows = pending;
    }
    rejected
}

/// Fast path for an event operation that can take ownership of the current
/// state. Upsert is the hot reducer path for scanner/watchlist pages; it moves
/// the rows vector out instead of deep-cloning the page and the rows twice.
fn apply_operation_owned(
    state: Value,
    rule: &LiveRule,
    frame: &Frame,
    operation: &RuleOperation,
) -> RuleApplication {
    if operation.op != ReducerOperation::Upsert {
        return apply_operation(&state, rule, &Value::Object(frame.clone()), operation);
    }
    let rows_path = operation.rows.as_deref().or(rule.state.rows.as_deref());
    let rows_value = rows_path.and_then(|path| get_path_in_frame(frame, path));
    let rows = rows_value.and_then(Value::as_array);
    let single_row;
    let incoming: &[Value] = if let Some(rows) = rows {
        rows
    } else if let Some(path) = operation.row.as_deref() {
        single_row = [get_path_in_frame(frame, path)
            .cloned()
            .unwrap_or(Value::Null)];
        &single_row
    } else {
        return RuleApplication { state, rejected: 1 };
    };
    let mut rejected = 0usize;
    match rule.state.kind {
        StateKind::Page => {
            let mut page = match state {
                Value::Object(page) => page,
                _ => Map::new(),
            };
            let mut next = match page.remove("rows") {
                Some(Value::Array(rows)) => rows,
                _ => Vec::new(),
            };
            rejected += upsert_rows(&mut next, incoming, rule, operation);
            page.insert(
                "rows".into(),
                Value::Array(cap_rows(next, rule.state.cap, true)),
            );
            RuleApplication {
                state: Value::Object(page),
                rejected,
            }
        }
        StateKind::Collection => {
            let mut next = match state {
                Value::Array(rows) => rows,
                _ => Vec::new(),
            };
            rejected += upsert_rows(&mut next, incoming, rule, operation);
            RuleApplication {
                state: Value::Array(cap_rows(next, rule.state.cap, true)),
                rejected,
            }
        }
        _ => RuleApplication { state, rejected: 0 },
    }
}

fn apply_operation(
    state: &Value,
    rule: &LiveRule,
    frame: &Value,
    operation: &RuleOperation,
) -> RuleApplication {
    let kind = rule.state.kind;
    let rows_path = operation.rows.as_deref().or(rule.state.rows.as_deref());
    let rows_value = rows_path.and_then(|path| get_path(frame, path));
    let rows = rows_value.as_ref().and_then(Value::as_array);
    let mut rejected = 0usize;

    match operation.op {
        ReducerOperation::Replace => {
            let state = match kind {
                StateKind::Single => path_named(frame, operation.value.as_deref()),
                StateKind::Counter => {
                    let value = path_named(frame, operation.value.as_deref());
                    if value.is_object() {
                        value
                    } else {
                        Value::Object(Map::new())
                    }
                }
                StateKind::Page => {
                    let rows = rows.cloned().unwrap_or_default();
                    let cursor = cursor_value(
                        frame,
                        operation.cursor.as_deref(),
                        rule.state.cursor.as_deref(),
                    );
                    let next_cursor = cursor_value(
                        frame,
                        operation.next_cursor.as_deref(),
                        rule.state.next_cursor.as_deref(),
                    );
                    let prev_cursor = cursor_value(
                        frame,
                        operation.prev_cursor.as_deref(),
                        rule.state.prev_cursor.as_deref(),
                    );
                    page_state(rows, cursor, next_cursor, prev_cursor)
                }
                _ => Value::Array(rows.cloned().unwrap_or_default()),
            };
            RuleApplication { state, rejected }
        }

        ReducerOperation::Upsert => {
            let Some(incoming) = incoming_rows(frame, operation, rows) else {
                return RuleApplication {
                    state: state.clone(),
                    rejected: 1,
                };
            };
            match kind {
                StateKind::Collection => {
                    let mut next = state.as_array().cloned().unwrap_or_default();
                    rejected += upsert_rows(&mut next, &incoming, rule, operation);
                    RuleApplication {
                        state: Value::Array(cap_rows(next, rule.state.cap, true)),
                        rejected,
                    }
                }
                StateKind::Page => {
                    let mut page = state.as_object().cloned().unwrap_or_default();
                    let mut next = page
                        .get("rows")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    rejected += upsert_rows(&mut next, &incoming, rule, operation);
                    page.insert(
                        "rows".into(),
                        Value::Array(cap_rows(next, rule.state.cap, true)),
                    );
                    RuleApplication {
                        state: Value::Object(page),
                        rejected,
                    }
                }
                _ => RuleApplication {
                    state: state.clone(),
                    rejected,
                },
            }
        }

        ReducerOperation::Insert => {
            let Some(incoming) = incoming_rows(frame, operation, rows) else {
                return RuleApplication {
                    state: state.clone(),
                    rejected: 1,
                };
            };
            match kind {
                StateKind::Collection => {
                    let mut next = state.as_array().cloned().unwrap_or_default();
                    for row in &incoming {
                        let Some(key) = row_key(row, Some(rule), operation.key.as_deref()) else {
                            rejected += 1;
                            continue;
                        };
                        if find_row(&next, rule, operation.key.as_deref(), &key).is_none() {
                            next.insert(0, row.clone());
                        }
                    }
                    RuleApplication {
                        state: Value::Array(cap_rows(next, rule.state.cap, true)),
                        rejected,
                    }
                }
                StateKind::Page => {
                    let mut page = state.as_object().cloned().unwrap_or_default();
                    let mut next = page
                        .get("rows")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    for row in &incoming {
                        let Some(key) = row_key(row, Some(rule), operation.key.as_deref()) else {
                            rejected += 1;
                            continue;
                        };
                        if find_row(&next, rule, operation.key.as_deref(), &key).is_none() {
                            next.insert(0, row.clone());
                        }
                    }
                    page.insert(
                        "rows".into(),
                        Value::Array(cap_rows(next, rule.state.cap, true)),
                    );
                    RuleApplication {
                        state: Value::Object(page),
                        rejected,
                    }
                }
                _ => RuleApplication {
                    state: state.clone(),
                    rejected,
                },
            }
        }

        ReducerOperation::Remove => {
            let Some(rows) = rows else {
                return RuleApplication {
                    state: state.clone(),
                    rejected: 1,
                };
            };
            let mut keys = BTreeSet::new();
            for row in rows {
                match row {
                    Value::String(key) => {
                        keys.insert(key.clone());
                    }
                    Value::Number(number) => {
                        keys.insert(number.to_string());
                    }
                    Value::Object(_) => match row_key(row, Some(rule), operation.key.as_deref()) {
                        Some(key) => {
                            keys.insert(key);
                        }
                        None => rejected += 1,
                    },
                    _ => rejected += 1,
                }
            }
            let on_missing = operation.on_missing.or(rule.state.on_missing);
            let matches = |row: &Value| {
                row_key(row, Some(rule), operation.key.as_deref())
                    .map(|key| keys.contains(&key))
                    .unwrap_or(false)
            };
            let current = match kind {
                StateKind::Page => state
                    .get("rows")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default(),
                _ => state.as_array().cloned().unwrap_or_default(),
            };
            if on_missing == Some(OnMissing::Error) {
                for key in &keys {
                    let present = current.iter().any(|row| {
                        row_key(row, Some(rule), operation.key.as_deref()).as_deref()
                            == Some(key.as_str())
                    });
                    if !present {
                        rejected += 1;
                    }
                }
            }
            let next: Vec<Value> = current.into_iter().filter(|row| !matches(row)).collect();
            let state = match kind {
                StateKind::Page => {
                    let mut page = state.as_object().cloned().unwrap_or_default();
                    page.insert("rows".into(), Value::Array(next));
                    Value::Object(page)
                }
                _ => Value::Array(next),
            };
            RuleApplication { state, rejected }
        }

        ReducerOperation::Patch => {
            let on_missing = operation.on_missing.or(rule.state.on_missing);
            match kind {
                StateKind::Page | StateKind::Collection => {
                    if kind == StateKind::Page && rows.is_none() {
                        if let Some(Value::Object(incoming)) = operation
                            .value
                            .as_deref()
                            .and_then(|path| get_path(frame, path))
                        {
                            let mut page = state.as_object().cloned().unwrap_or_default();
                            for (field, value) in incoming {
                                page.insert(field, value);
                            }
                            return RuleApplication {
                                state: Value::Object(page),
                                rejected,
                            };
                        }
                    }
                    let Some(rows) = rows else {
                        return RuleApplication {
                            state: state.clone(),
                            rejected: 1,
                        };
                    };
                    let mut next = if kind == StateKind::Page {
                        state
                            .get("rows")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default()
                    } else {
                        state.as_array().cloned().unwrap_or_default()
                    };
                    for incoming in rows {
                        if !is_plain_object(incoming) {
                            rejected += 1;
                            continue;
                        }
                        let Some(key) = row_key(incoming, Some(rule), operation.key.as_deref())
                        else {
                            rejected += 1;
                            continue;
                        };
                        match find_row(&next, rule, operation.key.as_deref(), &key) {
                            Some(index) => {
                                if let Some(patched) = merge_fields(
                                    &next[index],
                                    incoming,
                                    operation.fields.as_deref(),
                                ) {
                                    next[index] = patched;
                                }
                            }
                            None => {
                                if on_missing == Some(OnMissing::Insert) {
                                    next.insert(0, incoming.clone());
                                } else if on_missing == Some(OnMissing::Error) {
                                    rejected += 1;
                                }
                            }
                        }
                    }
                    let state = if kind == StateKind::Page {
                        let mut page = state.as_object().cloned().unwrap_or_default();
                        page.insert("rows".into(), Value::Array(next));
                        Value::Object(page)
                    } else {
                        Value::Array(next)
                    };
                    RuleApplication { state, rejected }
                }
                StateKind::Single | StateKind::Counter => {
                    let incoming = operation
                        .value
                        .as_deref()
                        .and_then(|path| get_path(frame, path))
                        .or_else(|| frame.get("data").cloned())
                        .unwrap_or(Value::Null);
                    if !is_plain_object(&incoming) {
                        return RuleApplication {
                            state: state.clone(),
                            rejected: 1,
                        };
                    }
                    let mut current = state.as_object().cloned().unwrap_or_default();
                    if let Value::Object(incoming) = incoming {
                        for (field, value) in incoming {
                            if let Some(fields) = operation.fields.as_ref() {
                                if !fields.iter().any(|allowed| allowed == &field) {
                                    continue;
                                }
                            }
                            current.insert(field, value);
                        }
                    }
                    RuleApplication {
                        state: Value::Object(current),
                        rejected,
                    }
                }
                _ => RuleApplication {
                    state: state.clone(),
                    rejected,
                },
            }
        }

        ReducerOperation::Append | ReducerOperation::Prepend => {
            let Some(rows) = rows else {
                return RuleApplication {
                    state: state.clone(),
                    rejected: 1,
                };
            };
            let dedupe = operation.dedupe.as_deref().or(rule.state.key.as_deref());
            let mut next = state.as_array().cloned().unwrap_or_default();
            let mut incoming = Vec::with_capacity(rows.len());
            for row in rows {
                if dedupe.is_some() {
                    match row_key(row, Some(rule), dedupe) {
                        Some(key) => {
                            next.retain(|existing| {
                                row_key(existing, Some(rule), dedupe).as_deref()
                                    != Some(key.as_str())
                            });
                            incoming.push(row.clone());
                        }
                        None => rejected += 1,
                    }
                } else {
                    incoming.push(row.clone());
                }
            }
            if operation.op == ReducerOperation::Prepend {
                let mut combined = incoming;
                combined.append(&mut next);
                next = combined;
                if let Some(cap) = rule.state.cap {
                    next.truncate(cap);
                }
            } else {
                next.extend(incoming);
                if let Some(cap) = rule.state.cap {
                    if next.len() > cap {
                        next.drain(0..next.len() - cap);
                    }
                }
            }
            RuleApplication {
                state: Value::Array(next),
                rejected,
            }
        }

        ReducerOperation::UpsertAt => {
            let Some(rows) = rows else {
                return RuleApplication {
                    state: state.clone(),
                    rejected: 1,
                };
            };
            let time_field = rule.state.time.as_deref().unwrap_or("time");
            let mut next = state.as_array().cloned().unwrap_or_default();
            for row in rows {
                let Some(time) = row
                    .get_time(time_field)
                    .or_else(|| get_path(row, time_field).and_then(|value| number_of(&value)))
                else {
                    rejected += 1;
                    continue;
                };
                let existing = next.iter().position(|candidate| {
                    get_path(candidate, time_field)
                        .and_then(|value| number_of(&value))
                        .map(|candidate_time| candidate_time == time)
                        .unwrap_or(false)
                });
                match existing {
                    Some(index) => next[index] = row.clone(),
                    None => next.push(row.clone()),
                }
            }
            next.sort_by(|a, b| {
                let left = get_path(a, time_field).and_then(|value| number_of(&value));
                let right = get_path(b, time_field).and_then(|value| number_of(&value));
                left.partial_cmp(&right)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            if let Some(cap) = rule.state.cap {
                if next.len() > cap {
                    next.drain(0..next.len() - cap);
                }
            }
            RuleApplication {
                state: Value::Array(next),
                rejected,
            }
        }

        ReducerOperation::Cursor => {
            if kind != StateKind::Page {
                return RuleApplication {
                    state: state.clone(),
                    rejected,
                };
            }
            let mut page = state.as_object().cloned().unwrap_or_default();
            if let Some(path) = operation.cursor.as_deref() {
                page.insert(
                    "cursor".into(),
                    get_path(frame, path).unwrap_or(Value::Null),
                );
            }
            if let Some(path) = operation.next_cursor.as_deref() {
                page.insert(
                    "nextCursor".into(),
                    get_path(frame, path).unwrap_or(Value::Null),
                );
            }
            if let Some(path) = operation.prev_cursor.as_deref() {
                page.insert(
                    "prevCursor".into(),
                    get_path(frame, path).unwrap_or(Value::Null),
                );
            }
            RuleApplication {
                state: Value::Object(page),
                rejected,
            }
        }

        ReducerOperation::Increment => {
            if kind != StateKind::Counter {
                return RuleApplication {
                    state: state.clone(),
                    rejected,
                };
            }
            let incoming = operation
                .value
                .as_deref()
                .and_then(|path| get_path(frame, path))
                .or_else(|| frame.get("data").cloned())
                .unwrap_or(Value::Null);
            let Value::Object(incoming) = incoming else {
                return RuleApplication {
                    state: state.clone(),
                    rejected: 1,
                };
            };
            let mut current = state.as_object().cloned().unwrap_or_default();
            for (field, value) in incoming {
                match value {
                    Value::Number(number) => {
                        let increment = number.as_f64().unwrap_or(0.0);
                        let existing = current.get(&field).and_then(Value::as_f64).unwrap_or(0.0);
                        current.insert(field, number_value(existing + increment));
                    }
                    other @ (Value::String(_) | Value::Bool(_)) => {
                        current.insert(field, other);
                    }
                    _ => {}
                }
            }
            RuleApplication {
                state: Value::Object(current),
                rejected,
            }
        }

        ReducerOperation::Reset => RuleApplication {
            state: empty_state(Some(kind.as_str())),
            rejected,
        },
    }
}

fn path_named(frame: &Value, path: Option<&str>) -> Value {
    path.and_then(|path| get_path(frame, path))
        .unwrap_or(Value::Null)
}

fn cursor_value(frame: &Value, operation_path: Option<&str>, state_path: Option<&str>) -> Value {
    operation_path
        .or(state_path)
        .and_then(|path| get_path(frame, path))
        .unwrap_or(Value::Null)
}

fn page_state(rows: Vec<Value>, cursor: Value, next_cursor: Value, prev_cursor: Value) -> Value {
    let mut page = Map::new();
    page.insert("rows".into(), Value::Array(rows));
    page.insert("cursor".into(), cursor);
    page.insert("nextCursor".into(), next_cursor);
    page.insert("prevCursor".into(), prev_cursor);
    Value::Object(page)
}

fn incoming_rows(
    frame: &Value,
    operation: &RuleOperation,
    rows: Option<&Vec<Value>>,
) -> Option<Vec<Value>> {
    if let Some(rows) = rows {
        return Some(rows.clone());
    }
    operation
        .row
        .as_deref()
        .map(|path| vec![get_path(frame, path).unwrap_or(Value::Null)])
}

fn find_row(
    rows: &[Value],
    rule: &LiveRule,
    key_template: Option<&str>,
    key: &str,
) -> Option<usize> {
    rows.iter()
        .position(|row| row_key(row, Some(rule), key_template).as_deref() == Some(key))
}

fn cap_rows(mut rows: Vec<Value>, cap: Option<usize>, from_head: bool) -> Vec<Value> {
    if let Some(cap) = cap {
        if rows.len() > cap {
            if from_head {
                rows.truncate(cap);
            } else {
                rows.drain(0..rows.len() - cap);
            }
        }
    }
    rows
}

fn merge_fields(existing: &Value, incoming: &Value, fields: Option<&[String]>) -> Option<Value> {
    let mut patched = existing.as_object().cloned()?;
    let incoming = incoming.as_object()?;
    for (field, value) in incoming {
        if let Some(fields) = fields {
            if !fields.iter().any(|allowed| allowed == field) {
                continue;
            }
        }
        patched.insert(field.clone(), value.clone());
    }
    Some(Value::Object(patched))
}

pub fn number_of(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => text.parse::<f64>().ok(),
        _ => None,
    }
}

fn number_value(value: f64) -> Value {
    if value.fract() == 0.0 && value.abs() <= i64::MAX as f64 {
        Value::Number(serde_json::Number::from(value as i64))
    } else {
        serde_json::Number::from_f64(value)
            .map(Value::Number)
            .unwrap_or(Value::Null)
    }
}

trait TimeLookup {
    fn get_time(&self, field: &str) -> Option<f64>;
}

impl TimeLookup for Value {
    fn get_time(&self, field: &str) -> Option<f64> {
        get_path(self, field).and_then(|value| number_of(&value))
    }
}

/// Canonical managed state used by conformance snapshots.
pub fn canonical_rule_state(state: &Value, rule: Option<&LiveRule>) -> Value {
    let Some(rule) = rule else {
        return state.clone();
    };
    match rule.state.kind {
        StateKind::Collection => {
            let mut rows = state.as_array().cloned().unwrap_or_default();
            rows.sort_by(|left, right| {
                let left = row_key(left, Some(rule), None).unwrap_or_default();
                let right = row_key(right, Some(rule), None).unwrap_or_default();
                compare_code_points(&left, &right)
            });
            Value::Array(rows)
        }
        StateKind::Timeseries => {
            let time_field = rule.state.time.as_deref().unwrap_or("time");
            let mut rows = state.as_array().cloned().unwrap_or_default();
            rows.sort_by(|left, right| {
                let left = get_path(left, time_field).and_then(|value| number_of(&value));
                let right = get_path(right, time_field).and_then(|value| number_of(&value));
                left.partial_cmp(&right)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            Value::Array(rows)
        }
        _ => sort_value(state),
    }
}

/// Serialize a rule to canonical JSON. Useful for fingerprints and diagnostics.
pub fn canonical_rule_json(rule: &LiveRule) -> String {
    canonical_json(&serde_json::to_value(rule).unwrap_or(Value::Null))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn frame(value: Value) -> Frame {
        value.as_object().unwrap().clone()
    }

    #[test]
    fn registry_rejects_duplicates() {
        let rule = LiveRule {
            id: "r".into(),
            version: 1,
            topics: vec!["t".into()],
            identity: vec![],
            params_schema: None,
            auth: None,
            delivery: RuleDelivery::default(),
            state: RuleState::default(),
            events: vec![],
            resync: RuleResync::default(),
            diagnostics: None,
        };
        assert!(RuleRegistry::new([rule.clone()]).is_ok());
        assert!(RuleRegistry::new([rule.clone(), rule]).is_err());
    }

    #[test]
    fn canonical_collection_sorts_by_key() {
        let rule = LiveRule {
            id: "c".into(),
            version: 1,
            topics: vec!["t".into()],
            identity: vec![],
            params_schema: None,
            auth: None,
            delivery: RuleDelivery::default(),
            state: RuleState {
                kind: StateKind::Collection,
                key: Some("id".into()),
                ..RuleState::default()
            },
            events: vec![],
            resync: RuleResync::default(),
            diagnostics: None,
        };
        let state = json!([{"id": "b"}, {"id": "a"}]);
        assert_eq!(
            canonical_rule_state(&state, Some(&rule)),
            json!([{"id": "a"}, {"id": "b"}])
        );
    }

    #[test]
    fn cursor_operation_updates_without_rows() {
        let rule = LiveRule {
            id: "p".into(),
            version: 1,
            topics: vec!["t".into()],
            identity: vec![],
            params_schema: None,
            auth: None,
            delivery: RuleDelivery::default(),
            state: RuleState {
                kind: StateKind::Page,
                ..RuleState::default()
            },
            events: vec![RuleOperation {
                event: "E".into(),
                op: ReducerOperation::Cursor,
                rows: None,
                row: None,
                value: None,
                key: None,
                cursor: Some("$.data.cursor".into()),
                next_cursor: Some("$.data.nextCursor".into()),
                prev_cursor: None,
                fields: None,
                on_missing: None,
                dedupe: None,
            }],
            resync: RuleResync::default(),
            diagnostics: None,
        };
        let initial =
            json!({"rows": [{"a": 1}], "cursor": null, "nextCursor": null, "prevCursor": null});
        let applied = apply_rule_event(
            &initial,
            Some(&rule),
            &frame(json!({"event": "E", "data": {"cursor": "c2"}})),
        );
        assert_eq!(applied.state["rows"], json!([{"a": 1}]));
        assert_eq!(applied.state["cursor"], json!("c2"));
        assert_eq!(applied.state["nextCursor"], Value::Null);
    }
}
