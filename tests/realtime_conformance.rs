//! Executes every fixture in `ir/conformance/` against the native runtime.
//!
//! The action vocabulary, subset matching, placeholders, and canonical-state
//! comparison mirror `ir/conformance/README.md` and the reference runners in
//! `tools/realtime-conformance/`.

use opendex::realtime::{
    canonical::{canonical_json, sha256_hex},
    deep_equal, FakeTransport, LiveRule, ManualClock, RealtimeEvent, RealtimeSession,
    SessionConfig, SessionOptions, SubscribeRequest, Subscription, SubscriptionStatus, TopicAuth,
    TopicMetadata,
};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};

const FIXTURE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../ir/conformance");

#[derive(Clone, Copy, PartialEq, Eq)]
enum MatchMode {
    Subset,
    Exact,
}

struct Harness {
    session: RealtimeSession,
    transport: FakeTransport,
    handles: BTreeMap<String, Subscription>,
    events: BTreeMap<String, VecDeque<RealtimeEvent>>,
    trace_events: BTreeMap<String, Vec<Value>>,
    sent_index: usize,
}

impl Harness {
    fn new(fixture: &Value) -> Self {
        let mut config = SessionConfig::default();
        if let Some(source) = fixture.get("config") {
            if let Some(value) = source.get("commandTimeoutMs").and_then(Value::as_u64) {
                config.command_timeout_ms = value;
            }
            if let Some(value) = source.get("reconnectDelayMs").and_then(Value::as_u64) {
                config.reconnect_delay_ms = value;
            }
            if let Some(value) = source.get("batchWindowMs").and_then(Value::as_u64) {
                config.batch_window_ms = value;
            }
            if let Some(value) = source.get("maxQueuedEvents").and_then(Value::as_u64) {
                config.max_queued_events = value as usize;
            }
            if let Some(value) = source.get("snapshotTimeoutMs").and_then(Value::as_u64) {
                config.snapshot_timeout_ms = value;
            }
            if let Some(value) = source.get("livenessTimeoutMs").and_then(Value::as_u64) {
                config.liveness_timeout_ms = value;
            }
        }

        let mut topics = BTreeMap::new();
        if let Some(entries) = fixture.get("topics").and_then(Value::as_array) {
            for entry in entries {
                let Some(name) = entry.get("name").and_then(Value::as_str) else {
                    continue;
                };
                let auth = match entry.get("auth").and_then(Value::as_str) {
                    Some("none") => TopicAuth::None,
                    Some("required") => TopicAuth::Required,
                    _ => TopicAuth::Optional,
                };
                let auth_owned = entry
                    .get("authOwned")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                topics.insert(name.to_string(), TopicMetadata { auth, auth_owned });
            }
        }

        let rules: Vec<LiveRule> = fixture
            .get("rule")
            .filter(|rule| !rule.is_null())
            .map(|rule| {
                serde_json::from_value::<LiveRule>(rule.clone())
                    .unwrap_or_else(|error| panic!("invalid fixture rule: {error}"))
            })
            .into_iter()
            .collect();

        let transport = FakeTransport::new();
        let options =
            SessionOptions::with_manual_clock(Box::new(transport.clone()), ManualClock::new())
                .with_config(config)
                .with_topics(topics)
                .with_rules(rules);
        let session = RealtimeSession::new(options).expect("session");
        Self {
            session,
            transport,
            handles: BTreeMap::new(),
            events: BTreeMap::new(),
            trace_events: BTreeMap::new(),
            sent_index: 0,
        }
    }

    fn last_request_id(&self) -> Option<String> {
        self.transport.last_request_id()
    }

    /// Drain delivered events into per-handle queues before an assertion consumes
    /// them, and append their normalized form to the trace.
    fn capture_events(&mut self) {
        let pending: Vec<(String, Vec<RealtimeEvent>)> = self
            .handles
            .iter()
            .map(|(id, handle)| (id.clone(), handle.events().drain()))
            .collect();
        for (id, events) in pending {
            let trace = self.trace_events.entry(id.clone()).or_default();
            let queue = self.events.entry(id).or_default();
            for event in events {
                trace.push(trace_event(&event));
                queue.push_back(event);
            }
        }
    }

    fn trace_digest(&self) -> String {
        let states: Map<String, Value> = self
            .handles
            .iter()
            .map(|(id, handle)| (id.clone(), handle.canonical_snapshot()))
            .collect();
        let trace = serde_json::json!({
            "events": self.trace_events,
            "states": Value::Object(states),
        });
        sha256_hex(canonical_json(&trace).as_bytes())
    }

    /// Resolve `$lastRequestId`, `$requestId:<id>`, and `$subId:<id>` inside
    /// inbound frames. `$any` and `$notNull` are left for the matcher.
    fn resolve_inbound(&self, value: &Value) -> Value {
        match value {
            Value::String(text) => {
                if text == "$lastRequestId" {
                    return self
                        .last_request_id()
                        .map(Value::String)
                        .unwrap_or(Value::Null);
                }
                if let Some(id) = text.strip_prefix("$requestId:") {
                    return self
                        .handles
                        .get(id)
                        .and_then(|handle| handle.request_id())
                        .map(Value::String)
                        .unwrap_or(Value::Null);
                }
                if let Some(id) = text.strip_prefix("$subId:") {
                    return self
                        .handles
                        .get(id)
                        .and_then(|handle| handle.sub_id())
                        .map(Value::String)
                        .unwrap_or(Value::Null);
                }
                value.clone()
            }
            Value::Array(items) => Value::Array(
                items
                    .iter()
                    .map(|item| self.resolve_inbound(item))
                    .collect(),
            ),
            Value::Object(map) => {
                let mut out = Map::new();
                for (key, item) in map {
                    out.insert(key.clone(), self.resolve_inbound(item));
                }
                Value::Object(out)
            }
            _ => value.clone(),
        }
    }

    fn placeholder(&self, expected: &Value, actual: &Value) -> Option<bool> {
        let text = expected.as_str()?;
        if text == "$any" {
            return Some(true);
        }
        if text == "$notNull" {
            return Some(!actual.is_null());
        }
        if text == "$lastRequestId" {
            return Some(actual.as_str() == self.last_request_id().as_deref());
        }
        if let Some(id) = text.strip_prefix("$requestId:") {
            let request_id = self.handles.get(id).and_then(|handle| handle.request_id());
            return Some(actual.as_str() == request_id.as_deref());
        }
        if let Some(id) = text.strip_prefix("$subId:") {
            let sub_id = self.handles.get(id).and_then(|handle| handle.sub_id());
            return Some(actual.as_str() == sub_id.as_deref());
        }
        None
    }

    fn matches(&self, expected: &Value, actual: &Value, mode: MatchMode) -> bool {
        if let Some(result) = self.placeholder(expected, actual) {
            return result;
        }
        match expected {
            Value::Array(items) => match actual {
                Value::Array(other) if items.len() == other.len() => items
                    .iter()
                    .zip(other.iter())
                    .all(|(left, right)| self.matches(left, right, MatchMode::Exact)),
                _ => false,
            },
            Value::Object(map) => {
                let Some(other) = actual.as_object() else {
                    return false;
                };
                for (key, value) in map {
                    let Some(actual_value) = other.get(key) else {
                        return false;
                    };
                    if !self.matches(value, actual_value, mode) {
                        return false;
                    }
                }
                if mode == MatchMode::Exact {
                    let mut expected_keys: Vec<&String> = map.keys().collect();
                    let mut actual_keys: Vec<&String> = other.keys().collect();
                    expected_keys.sort();
                    actual_keys.sort();
                    return expected_keys == actual_keys;
                }
                true
            }
            _ => expected == actual,
        }
    }

    fn run_step(&mut self, step: &Value) -> Result<(), String> {
        let action = step
            .get("action")
            .and_then(Value::as_str)
            .ok_or_else(|| "step has no action".to_string())?;

        match action {
            "subscribe" => {
                let id = required_str(step, "id")?;
                let topic = required_str(step, "topic")?;
                let key_params = step
                    .get("keyParams")
                    .cloned()
                    .unwrap_or_else(|| Value::Object(Map::new()));
                let params = step
                    .get("params")
                    .cloned()
                    .unwrap_or_else(|| Value::Object(Map::new()));
                let handle = self.session.subscribe_request(SubscribeRequest {
                    topic,
                    key_params,
                    params,
                });
                self.events.insert(id.clone(), VecDeque::new());
                self.trace_events.insert(id.clone(), Vec::new());
                self.handles.insert(id, handle);
            }
            "unsubscribe" => {
                let id = required_str(step, "id")?;
                let handle_id = self
                    .handles
                    .get(&id)
                    .map(Subscription::id)
                    .ok_or_else(|| format!("unknown handle {id}"))?;
                self.session
                    .unsubscribe(&handle_id)
                    .map_err(|error| format!("unsubscribe {id}: {error}"))?;
            }
            "updateParams" => {
                let id = required_str(step, "id")?;
                let handle_id = self
                    .handles
                    .get(&id)
                    .map(Subscription::id)
                    .ok_or_else(|| format!("unknown handle {id}"))?;
                let params = step
                    .get("params")
                    .cloned()
                    .unwrap_or_else(|| Value::Object(Map::new()));
                self.session
                    .update_params(&handle_id, params)
                    .map_err(|error| format!("updateParams {id}: {error}"))?;
            }
            "updateSource" => {
                let id = required_str(step, "id")?;
                let handle_id = self
                    .handles
                    .get(&id)
                    .map(Subscription::id)
                    .ok_or_else(|| format!("unknown handle {id}"))?;
                let source = required_str(step, "source")?;
                let params = step
                    .get("params")
                    .cloned()
                    .unwrap_or_else(|| Value::Object(Map::new()));
                self.session
                    .update_source(&handle_id, &source, params)
                    .map_err(|error| format!("updateSource {id}: {error}"))?;
            }
            "auth" => {
                let token = required_str(step, "token")?;
                self.session
                    .auth(&token)
                    .map_err(|error| format!("auth: {error}"))?;
            }
            "deauth" => {
                self.session
                    .deauth()
                    .map_err(|error| format!("deauth: {error}"))?;
            }
            "ping" => {
                self.session
                    .ping()
                    .map_err(|error| format!("ping: {error}"))?;
            }
            "close" => self.session.close(),
            "receive" => {
                let frame = step
                    .get("frame")
                    .ok_or_else(|| "receive: missing frame".to_string())?;
                self.session.receive(self.resolve_inbound(frame));
            }
            "transportClose" => {
                let code = step.get("code").and_then(Value::as_u64).unwrap_or(1006) as u16;
                let reason = step
                    .get("reason")
                    .and_then(Value::as_str)
                    .unwrap_or("closed");
                self.session.transport_close(code, reason);
            }
            "advanceTime" => {
                let ms = step
                    .get("ms")
                    .and_then(Value::as_u64)
                    .ok_or_else(|| "advanceTime: missing ms".to_string())?;
                self.session.advance_time(ms);
            }
            "flush" => self.session.flush_all(),
            "provideSnapshot" => {
                let data = step.get("data").cloned().unwrap_or(Value::Null);
                self.session
                    .provide_snapshot(data)
                    .map_err(|error| format!("provideSnapshot: {error}"))?;
            }
            "expectSend" => {
                let frames = self.transport.sent_frames();
                let actual = frames
                    .get(self.sent_index)
                    .ok_or_else(|| "expected outbound frame but none remained".to_string())?;
                self.sent_index += 1;
                let expected = step
                    .get("frame")
                    .ok_or_else(|| "expectSend: missing frame".to_string())?;
                let mode = match_mode(step);
                if !self.matches(expected, actual, mode) {
                    return Err(format!(
                        "outbound frame mismatch\n  expected {}\n  actual   {}",
                        expected, actual
                    ));
                }
            }
            "expectNoSend" => {
                let count = self.transport.sent_count();
                if self.sent_index != count {
                    let frames = self.transport.sent_frames();
                    let remaining: Vec<&Value> = frames.iter().skip(self.sent_index).collect();
                    return Err(format!(
                        "expected no outbound frame, but {} remained: {:?}",
                        count - self.sent_index,
                        remaining
                    ));
                }
            }
            "expectSubscribeResult" => {
                let id = required_str(step, "id")?;
                let handle = self
                    .handles
                    .get(&id)
                    .ok_or_else(|| format!("unknown handle {id}"))?;
                let ok = step.get("ok").and_then(Value::as_bool).unwrap_or(true);
                let expected = if ok {
                    SubscriptionStatus::Ready
                } else {
                    SubscriptionStatus::Error
                };
                if handle.status() != expected {
                    return Err(format!(
                        "handle {id} status {:?}, expected {expected:?}",
                        handle.status()
                    ));
                }
            }
            "expectSubscribeError" => {
                let id = required_str(step, "id")?;
                let code = required_str(step, "code")?;
                let handle = self
                    .handles
                    .get(&id)
                    .ok_or_else(|| format!("unknown handle {id}"))?;
                let error = handle.error();
                if handle.status() != SubscriptionStatus::Error
                    || error.as_ref().map(|error| error.code_str()) != Some(code.as_str())
                {
                    return Err(format!(
                        "handle {id} error {:?}, expected {code}",
                        error.map(|error| error.code_str())
                    ));
                }
            }
            "expectEvent" => {
                let target = required_str(step, "target")?;
                let actual = if target == "*" {
                    self.session.next_protocol_event()
                } else {
                    self.events
                        .get_mut(&target)
                        .ok_or_else(|| format!("unknown event target {target}"))?
                        .pop_front()
                        .map(|event| event.to_value())
                };
                let actual = actual
                    .ok_or_else(|| format!("expected event for {target} but none remained"))?;
                let expected = step
                    .get("event")
                    .ok_or_else(|| "expectEvent: missing event".to_string())?;
                if !self.matches(expected, &actual, match_mode(step)) {
                    return Err(format!(
                        "event mismatch for {target}\n  expected {}\n  actual   {}",
                        expected, actual
                    ));
                }
            }
            "expectNoEvent" => {
                let target = required_str(step, "target")?;
                let remaining: Vec<Value> = if target == "*" {
                    self.session.protocol_events().to_vec()
                } else {
                    self.events
                        .get(&target)
                        .ok_or_else(|| format!("unknown event target {target}"))?
                        .iter()
                        .map(|event| event.to_value())
                        .collect()
                };
                if !remaining.is_empty() {
                    return Err(format!(
                        "expected no event for {target}, but found {}",
                        remaining
                            .first()
                            .map(|value| value.to_string())
                            .unwrap_or_default()
                    ));
                }
            }
            "expectState" => {
                let id = required_str(step, "id")?;
                let handle = self
                    .handles
                    .get(&id)
                    .ok_or_else(|| format!("unknown handle {id}"))?;
                let expected = step
                    .get("state")
                    .ok_or_else(|| "expectState: missing state".to_string())?;
                let actual = handle.canonical_snapshot();
                if !deep_equal(expected, &actual) {
                    return Err(format!(
                        "state mismatch for {id}\n  expected {}\n  actual   {}",
                        opendex::realtime::canonical::canonical_json(expected),
                        opendex::realtime::canonical::canonical_json(&actual)
                    ));
                }
            }
            "expectClosed" => {
                let id = required_str(step, "id")?;
                let reason = required_str(step, "reason")?;
                let handle = self
                    .handles
                    .get(&id)
                    .ok_or_else(|| format!("unknown handle {id}"))?;
                if handle.status() != SubscriptionStatus::Closed {
                    return Err(format!(
                        "handle {id} status {:?}, expected closed",
                        handle.status()
                    ));
                }
                if handle.close_reason().as_deref() != Some(reason.as_str()) {
                    return Err(format!(
                        "handle {id} close reason {:?}, expected {reason}",
                        handle.close_reason()
                    ));
                }
            }
            "expectSystemSubscription" => {
                let topic = required_str(step, "topic")?;
                let sub_id = required_str(step, "subId")?;
                if !self
                    .session
                    .system_subscriptions()
                    .iter()
                    .any(|subscription| {
                        subscription.topic == topic && subscription.sub_id == sub_id
                    })
                {
                    return Err(format!("system subscription {topic}/{sub_id} not found"));
                }
            }
            "expectSystemSubscriptions" => {
                let count = step
                    .get("count")
                    .and_then(Value::as_u64)
                    .ok_or_else(|| "expectSystemSubscriptions: missing count".to_string())?
                    as usize;
                if self.session.system_subscriptions().len() != count {
                    return Err(format!(
                        "system subscriptions {}, expected {count}",
                        self.session.system_subscriptions().len()
                    ));
                }
            }
            "expectDiagnostics" => {
                let expected = step
                    .get("diagnostics")
                    .ok_or_else(|| "expectDiagnostics: missing diagnostics".to_string())?;
                let actual = self.session.diagnostics().to_value();
                if !self.matches(expected, &actual, MatchMode::Subset) {
                    return Err(format!(
                        "diagnostics mismatch\n  expected {}\n  actual   {}",
                        expected, actual
                    ));
                }
            }
            "expectSnapshotRequest" => {
                let expected = step
                    .get("params")
                    .ok_or_else(|| "expectSnapshotRequest: missing params".to_string())?;
                let request = self.session.pending_snapshot_request().ok_or_else(|| {
                    "expected a snapshot request but none was pending".to_string()
                })?;
                if !deep_equal(expected, &request.params) {
                    return Err(format!(
                        "snapshot params mismatch\n  expected {}\n  actual   {}",
                        opendex::realtime::canonical::canonical_json(expected),
                        opendex::realtime::canonical::canonical_json(&request.params)
                    ));
                }
            }
            "expectResync" => {
                let event = self
                    .session
                    .next_resync_event()
                    .ok_or_else(|| "no resync event".to_string())?;
                if let Some(reason) = step.get("reason").and_then(Value::as_str) {
                    if event.get("reason").and_then(Value::as_str) != Some(reason) {
                        return Err(format!(
                            "resync reason {:?} != {reason}",
                            event.get("reason")
                        ));
                    }
                }
                if let Some(replayed) = step.get("replayed").and_then(Value::as_u64) {
                    if event.get("replayed").and_then(Value::as_u64) != Some(replayed) {
                        return Err(format!(
                            "resync replayed {:?} != {replayed}",
                            event.get("replayed")
                        ));
                    }
                }
                if let Some(dropped) = step.get("dropped").and_then(Value::as_u64) {
                    if event.get("dropped").and_then(Value::as_u64) != Some(dropped) {
                        return Err(format!(
                            "resync dropped {:?} != {dropped}",
                            event.get("dropped")
                        ));
                    }
                }
            }
            other => return Err(format!("unknown action {other}")),
        }
        Ok(())
    }
}

fn match_mode(step: &Value) -> MatchMode {
    match step.get("match").and_then(Value::as_str) {
        Some("exact") => MatchMode::Exact,
        _ => MatchMode::Subset,
    }
}

fn required_str(step: &Value, field: &str) -> Result<String, String> {
    step.get(field)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| format!("missing field {field}"))
}

/// Trace form of a delivered event: `{topic,event,eventType,data,meta}`, no raw.
fn trace_event(event: &RealtimeEvent) -> Value {
    let mut normalized = Map::new();
    for field in ["topic", "event", "eventType"] {
        if let Some(value) = event.raw.get(field).and_then(Value::as_str) {
            normalized.insert(field.to_string(), Value::String(value.to_string()));
        }
    }
    if let Some(data) = event.raw.get("data") {
        normalized.insert("data".into(), data.clone());
    }
    if let Some(meta) = event.raw.get("meta") {
        normalized.insert("meta".into(), meta.clone());
    }
    Value::Object(normalized)
}

fn fixture_paths() -> Vec<PathBuf> {
    let directory = Path::new(FIXTURE_DIR);
    let mut paths: Vec<PathBuf> = fs::read_dir(directory)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", directory.display()))
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.extension().and_then(|extension| extension.to_str()) == Some("json")
                && path.file_name().and_then(|name| name.to_str()) != Some("fixture.schema.json")
        })
        .collect();
    paths.sort();
    paths
}

fn run_fixture(path: &Path) -> Result<(String, String), String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let fixture: Value = serde_json::from_str(&text)
        .map_err(|error| format!("invalid JSON in {}: {error}", path.display()))?;
    let name = fixture
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("unnamed")
        .to_string();
    let mut harness = Harness::new(&fixture);
    let steps = fixture
        .get("steps")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{name}: missing steps"))?;
    for (index, step) in steps.iter().enumerate() {
        harness.run_step(step).map_err(|error| {
            format!(
                "{name} step {} ({}): {error}",
                index + 1,
                step.get("action").and_then(Value::as_str).unwrap_or("?")
            )
        })?;
        harness.capture_events();
    }
    let digest = harness.trace_digest();
    Ok((name, digest))
}

#[test]
fn all_conformance_fixtures() {
    let paths = fixture_paths();
    assert_eq!(paths.len(), 10, "expected the v0 fixture set");
    let mut failures = Vec::new();
    let mut traces = BTreeMap::new();
    for path in &paths {
        match run_fixture(path) {
            Ok((name, digest)) => {
                traces.insert(name, digest);
            }
            Err(error) => failures.push(error),
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} fixtures failed:\n{}",
        failures.len(),
        paths.len(),
        failures.join("\n\n")
    );

    if let Some(directory) = std::env::var_os("REALTIME_TRACE_DIR") {
        let directory = PathBuf::from(directory);
        fs::create_dir_all(&directory).unwrap_or_else(|error| {
            panic!(
                "cannot create trace directory {}: {error}",
                directory.display()
            )
        });
        let payload = serde_json::json!({"fixtures": traces});
        let path = directory.join("rust.json");
        fs::write(
            &path,
            serde_json::to_string_pretty(&payload).expect("trace serializes") + "\n",
        )
        .unwrap_or_else(|error| panic!("cannot write {}: {error}", path.display()));
    }
}
