//! Generated fast path for keyed page, collection, log, and timeseries rules.
//!
//! Rows keep their original JSON payload. The generated spec supplies the key
//! parts and the operation table, so the runtime owns the page order and a hash
//! key index instead of rescanning and re-rendering keys for every event. Every
//! rule without a generated spec uses the generic JSON reducer.

use crate::realtime::canonical::{empty_state, get_path_in_frame, get_path_ref, scalar_key};
use crate::realtime::protocol::Frame;
use crate::realtime::rules::{row_key, LiveRule, StateKind};
use crate::realtime::typed_rows_generated::{
    typed_rule_spec, TypedKeyPart, TypedOp, TypedOpKind, TypedRuleSpec,
};
use serde_json::{Map, Value};
use std::collections::{HashMap, VecDeque};

struct TypedRow {
    key: String,
    value: Value,
}

/// One typed page/collection/log state.
///
/// `order` holds arena indices so prepending a batch is O(batch). `index` maps
/// a row key to the first arena slot, matching the generic reducer's
/// first-match upsert semantics.
pub struct TypedRowsState {
    spec: &'static TypedRuleSpec,
    entries: Vec<Option<TypedRow>>,
    free: Vec<usize>,
    order: VecDeque<usize>,
    index: HashMap<String, usize>,
    cursor: Value,
    next_cursor: Value,
    prev_cursor: Value,
    extra: Map<String, Value>,
}

impl std::fmt::Debug for TypedRowsState {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TypedRowsState")
            .field("kind", &self.spec.kind)
            .field("rows", &self.order.len())
            .finish()
    }
}

impl TypedRowsState {
    pub fn empty(spec: &'static TypedRuleSpec) -> Self {
        Self {
            spec,
            entries: Vec::new(),
            free: Vec::new(),
            order: VecDeque::new(),
            index: HashMap::new(),
            cursor: Value::Null,
            next_cursor: Value::Null,
            prev_cursor: Value::Null,
            extra: Map::new(),
        }
    }

    pub fn from_value(spec: &'static TypedRuleSpec, value: Value) -> Self {
        let mut state = Self::empty(spec);
        if spec.kind == "page" {
            let Value::Object(mut page) = value else {
                return state;
            };
            state.cursor = page.remove("cursor").unwrap_or(Value::Null);
            state.next_cursor = page.remove("nextCursor").unwrap_or(Value::Null);
            state.prev_cursor = page.remove("prevCursor").unwrap_or(Value::Null);
            let rows = match page.remove("rows") {
                Some(Value::Array(rows)) => rows,
                _ => Vec::new(),
            };
            state.extra = page;
            state.replace_rows(&rows);
        } else if let Value::Array(rows) = value {
            state.replace_rows(&rows);
        }
        state
    }

    pub fn apply(&mut self, frame: &Frame) -> (bool, usize) {
        let Some(event) = frame.get("event").and_then(Value::as_str) else {
            return (false, 0);
        };
        let Some(operation) = self
            .spec
            .ops
            .iter()
            .find(|operation| operation.event == event)
        else {
            return (false, 0);
        };
        let rejected = match operation.kind {
            TypedOpKind::Replace => self.apply_replace(frame, operation),
            TypedOpKind::Upsert => self.apply_upsert(frame, operation),
            TypedOpKind::Insert => self.apply_insert(frame, operation),
            TypedOpKind::Prepend | TypedOpKind::Append => {
                self.apply_append_prepend(frame, operation)
            }
            TypedOpKind::Remove => self.apply_remove(frame, operation),
            TypedOpKind::Cursor => {
                self.apply_cursor(frame, operation);
                0
            }
        };
        (true, rejected)
    }

    pub fn value(&self) -> Value {
        let rows: Vec<Value> = self
            .order
            .iter()
            .filter_map(|index| self.entries[*index].as_ref().map(|row| row.value.clone()))
            .collect();
        if self.spec.kind == "page" {
            let mut page = self.extra.clone();
            page.insert("rows".into(), Value::Array(rows));
            page.insert("cursor".into(), self.cursor.clone());
            page.insert("nextCursor".into(), self.next_cursor.clone());
            page.insert("prevCursor".into(), self.prev_cursor.clone());
            return Value::Object(page);
        }
        Value::Array(rows)
    }

    fn incoming_rows<'a>(&self, frame: &'a Frame, operation: &TypedOp) -> Option<Vec<&'a Value>> {
        let path = if operation.rows.is_empty() {
            if self.spec.rows.is_empty() {
                None
            } else {
                Some(self.spec.rows)
            }
        } else {
            Some(operation.rows)
        };
        if let Some(path) = path {
            if let Some(Value::Array(rows)) = get_path_in_frame(frame, path) {
                return Some(rows.iter().collect());
            }
        }
        if !operation.row.is_empty() {
            return get_path_in_frame(frame, operation.row).map(|value| vec![value]);
        }
        None
    }

    fn key_for(&self, row: &Value) -> Option<String> {
        render_key(self.spec.key, row)
    }

    fn push(&mut self, row: TypedRow) -> usize {
        match self.free.pop() {
            Some(index) => {
                self.entries[index] = Some(row);
                index
            }
            None => {
                self.entries.push(Some(row));
                self.entries.len() - 1
            }
        }
    }

    fn rebuild_index(&mut self) {
        self.index.clear();
        for index in &self.order {
            if let Some(row) = self.entries[*index].as_ref() {
                self.index.entry(row.key.clone()).or_insert(*index);
            }
        }
    }

    fn replace_rows(&mut self, rows: &[Value]) {
        self.entries.clear();
        self.free.clear();
        self.order.clear();
        self.index.clear();
        for row in rows {
            let Some(key) = self.key_for(row) else {
                continue;
            };
            let index = self.push(TypedRow {
                key: key.clone(),
                value: row.clone(),
            });
            self.order.push_back(index);
            self.index.entry(key).or_insert(index);
        }
    }

    fn apply_replace(&mut self, frame: &Frame, operation: &TypedOp) -> usize {
        let rows_path = if operation.rows.is_empty() {
            self.spec.rows
        } else {
            operation.rows
        };
        let rows = if rows_path.is_empty() {
            Vec::new()
        } else {
            match get_path_in_frame(frame, rows_path) {
                Some(Value::Array(rows)) => rows.clone(),
                _ => Vec::new(),
            }
        };
        self.replace_rows(&rows);
        if self.spec.kind == "page" {
            self.cursor = cursor(frame, operation.cursor, self.spec.cursor);
            self.next_cursor = cursor(frame, operation.next_cursor, self.spec.next_cursor);
            self.prev_cursor = cursor(frame, operation.prev_cursor, self.spec.prev_cursor);
        }
        0
    }

    fn incoming(
        &self,
        frame: &Frame,
        operation: &TypedOp,
    ) -> Option<(Vec<(String, Value)>, usize)> {
        let rows = self.incoming_rows(frame, operation)?;
        let mut rejected = 0usize;
        let mut out = Vec::with_capacity(rows.len());
        for row in rows {
            if !row.is_object() {
                rejected += 1;
                continue;
            }
            match self.key_for(row) {
                Some(key) => out.push((key, row.clone())),
                None => rejected += 1,
            }
        }
        Some((out, rejected))
    }

    fn apply_upsert(&mut self, frame: &Frame, operation: &TypedOp) -> usize {
        let Some((incoming, rejected)) = self.incoming(frame, operation) else {
            return 1;
        };
        let mut pending: Vec<(String, Value)> = Vec::with_capacity(incoming.len());
        let mut pending_index: HashMap<String, usize> = HashMap::with_capacity(incoming.len());
        for (key, value) in incoming {
            if let Some(index) = self.index.get(&key).copied() {
                if let Some(row) = self.entries[index].as_mut() {
                    row.value = value;
                }
                continue;
            }
            if let Some(position) = pending_index.get(&key).copied() {
                pending[position].1 = value;
                continue;
            }
            pending_index.insert(key.clone(), pending.len());
            pending.push((key, value));
        }
        for (key, value) in pending {
            let index = self.push(TypedRow {
                key: key.clone(),
                value,
            });
            self.order.push_front(index);
            self.index.entry(key).or_insert(index);
        }
        self.trim_head();
        rejected
    }

    fn apply_insert(&mut self, frame: &Frame, operation: &TypedOp) -> usize {
        let Some((incoming, rejected)) = self.incoming(frame, operation) else {
            return 1;
        };
        let mut pending: Vec<(String, Value)> = Vec::with_capacity(incoming.len());
        let mut pending_index: HashMap<String, usize> = HashMap::with_capacity(incoming.len());
        for (key, value) in incoming {
            if self.index.contains_key(&key) {
                continue;
            }
            if let Some(position) = pending_index.get(&key).copied() {
                pending[position].1 = value;
                continue;
            }
            pending_index.insert(key.clone(), pending.len());
            pending.push((key, value));
        }
        for (key, value) in pending {
            let index = self.push(TypedRow {
                key: key.clone(),
                value,
            });
            self.order.push_front(index);
            self.index.entry(key).or_insert(index);
        }
        self.trim_head();
        rejected
    }

    fn apply_append_prepend(&mut self, frame: &Frame, operation: &TypedOp) -> usize {
        let Some(rows) = self.incoming_rows(frame, operation) else {
            return 1;
        };
        let mut rejected = 0usize;
        let mut incoming: Vec<(String, Value)> = Vec::with_capacity(rows.len());
        let mut incoming_keys: Vec<String> = Vec::new();
        for row in rows {
            if !row.is_object() {
                rejected += 1;
                continue;
            }
            let key = if operation.dedupe.is_empty() {
                self.key_for(row)
            } else {
                row_key(row, None, Some(operation.dedupe))
            };
            let Some(key) = key else {
                rejected += 1;
                continue;
            };
            incoming_keys.push(key.clone());
            incoming.push((key, row.clone()));
        }

        if !incoming_keys.is_empty() {
            let keys: std::collections::HashSet<&str> =
                incoming_keys.iter().map(|key| key.as_str()).collect();
            let mut removed = false;
            self.order.retain(|index| {
                let matches = self.entries[*index]
                    .as_ref()
                    .map(|row| keys.contains(row.key.as_str()))
                    .unwrap_or(false);
                removed |= matches;
                !matches
            });
            if removed {
                self.rebuild_index();
            }
        }

        if operation.kind == TypedOpKind::Prepend {
            for (key, value) in incoming.into_iter().rev() {
                let index = self.push(TypedRow {
                    key: key.clone(),
                    value,
                });
                self.order.push_front(index);
                self.index.entry(key).or_insert(index);
            }
            self.trim_head();
        } else {
            for (key, value) in incoming {
                let index = self.push(TypedRow {
                    key: key.clone(),
                    value,
                });
                self.order.push_back(index);
                self.index.entry(key).or_insert(index);
            }
            self.trim_tail();
        }
        rejected
    }

    fn apply_remove(&mut self, frame: &Frame, operation: &TypedOp) -> usize {
        let rows_path = if operation.rows.is_empty() {
            self.spec.rows
        } else {
            operation.rows
        };
        if rows_path.is_empty() {
            return 1;
        }
        let Some(Value::Array(rows)) = get_path_in_frame(frame, rows_path) else {
            return 1;
        };
        let mut keys: HashMap<String, ()> = HashMap::new();
        let mut rejected = 0usize;
        for row in rows {
            match row {
                Value::String(key) => {
                    keys.insert(key.clone(), ());
                }
                Value::Number(number) => {
                    keys.insert(number.to_string(), ());
                }
                Value::Object(_) => match self.key_for(row) {
                    Some(key) => {
                        keys.insert(key, ());
                    }
                    None => rejected += 1,
                },
                _ => rejected += 1,
            }
        }
        self.order.retain(|index| {
            !self.entries[*index]
                .as_ref()
                .map(|row| keys.contains_key(&row.key))
                .unwrap_or(false)
        });
        self.rebuild_index();
        rejected
    }

    fn apply_cursor(&mut self, frame: &Frame, operation: &TypedOp) {
        if self.spec.kind != "page" {
            return;
        }
        if !operation.cursor.is_empty() {
            self.cursor = get_path_in_frame(frame, operation.cursor)
                .cloned()
                .unwrap_or(Value::Null);
        }
        if !operation.next_cursor.is_empty() {
            self.next_cursor = get_path_in_frame(frame, operation.next_cursor)
                .cloned()
                .unwrap_or(Value::Null);
        }
        if !operation.prev_cursor.is_empty() {
            self.prev_cursor = get_path_in_frame(frame, operation.prev_cursor)
                .cloned()
                .unwrap_or(Value::Null);
        }
    }

    fn trim_head(&mut self) {
        let Some(cap) = self.spec.cap else {
            return;
        };
        while self.order.len() > cap {
            let Some(index) = self.order.pop_back() else {
                break;
            };
            let Some(row) = self.entries[index].take() else {
                continue;
            };
            self.free.push(index);
            if self.index.get(&row.key) != Some(&index) {
                continue;
            }
            self.index.remove(&row.key);
            let candidate = self.order.iter().copied().find(|candidate| {
                self.entries[*candidate]
                    .as_ref()
                    .map(|candidate| candidate.key == row.key)
                    .unwrap_or(false)
            });
            if let Some(candidate) = candidate {
                self.index.insert(row.key, candidate);
            }
        }
    }

    fn trim_tail(&mut self) {
        let Some(cap) = self.spec.cap else {
            return;
        };
        while self.order.len() > cap {
            let Some(index) = self.order.pop_front() else {
                break;
            };
            let Some(row) = self.entries[index].take() else {
                continue;
            };
            self.free.push(index);
            if self.index.get(&row.key) != Some(&index) {
                continue;
            }
            self.index.remove(&row.key);
            let candidate = self.order.iter().copied().find(|candidate| {
                self.entries[*candidate]
                    .as_ref()
                    .map(|candidate| candidate.key == row.key)
                    .unwrap_or(false)
            });
            if let Some(candidate) = candidate {
                self.index.insert(row.key, candidate);
            }
        }
    }
}

fn render_key(parts: &[TypedKeyPart], row: &Value) -> Option<String> {
    let mut out = String::new();
    for part in parts {
        if part.field.is_empty() {
            out.push_str(part.literal);
            continue;
        }
        out.push_str(&scalar_key(get_path_ref(row, part.field)?)?);
    }
    if out.contains('\u{0}') {
        return None;
    }
    Some(out)
}

fn cursor(frame: &Frame, operation_path: &str, state_path: &str) -> Value {
    let path = if operation_path.is_empty() {
        state_path
    } else {
        operation_path
    };
    if path.is_empty() {
        return Value::Null;
    }
    get_path_in_frame(frame, path)
        .cloned()
        .unwrap_or(Value::Null)
}

/// State representation that keeps generated keyed rules typed and falls back
/// to the generic JSON reducer for every other rule.
#[derive(Debug)]
pub enum ManagedState {
    Generic(Value),
    Typed(TypedRowsState),
}

impl ManagedState {
    pub fn empty(kind: Option<&str>) -> Self {
        Self::Generic(empty_state(kind))
    }

    pub fn empty_for(rule: Option<&LiveRule>) -> Self {
        if let Some(spec) = rule.and_then(|rule| typed_rule_spec(&rule.id)) {
            return Self::Typed(TypedRowsState::empty(spec));
        }
        Self::Generic(empty_state(
            rule.map(|rule| rule.state.kind).map(StateKind::as_str),
        ))
    }

    pub fn from_rule(rule: &LiveRule, value: Value) -> Self {
        if let Some(spec) = typed_rule_spec(&rule.id) {
            return Self::Typed(TypedRowsState::from_value(spec, value));
        }
        Self::Generic(value)
    }

    pub fn value(&self) -> Value {
        match self {
            Self::Generic(value) => value.clone(),
            Self::Typed(rows) => rows.value(),
        }
    }

    pub fn typed_mut(&mut self) -> Option<&mut TypedRowsState> {
        match self {
            Self::Typed(rows) => Some(rows),
            Self::Generic(_) => None,
        }
    }
}
