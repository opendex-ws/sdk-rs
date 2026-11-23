//! Frame model helpers: windows, routing topics, and topic templates.

use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

pub type Frame = Map<String, Value>;

pub fn frame_to_value(frame: &Frame) -> Value {
    Value::Object(frame.clone())
}

pub fn value_to_frame(value: &Value) -> Option<Frame> {
    value.as_object().cloned()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AckWindow {
    pub window_id: String,
    pub mode: Option<String>,
    pub start_cursor: Option<String>,
    pub end_cursor: Option<String>,
}

impl AckWindow {
    pub fn from_value(value: &Value) -> Option<Self> {
        let map = value.as_object()?;
        let window_id = map.get("windowId")?.as_str()?.to_string();
        let mode = map
            .get("mode")
            .and_then(Value::as_str)
            .filter(|mode| *mode == "fixed" || *mode == "live")
            .map(ToOwned::to_owned);
        let start_cursor = map
            .get("startCursor")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);
        let end_cursor = map
            .get("endCursor")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);
        Some(Self {
            window_id,
            mode,
            start_cursor,
            end_cursor,
        })
    }

    pub fn to_value(&self) -> Value {
        let mut map = Map::new();
        map.insert("windowId".into(), Value::String(self.window_id.clone()));
        if let Some(mode) = &self.mode {
            map.insert("mode".into(), Value::String(mode.clone()));
        }
        map.insert(
            "startCursor".into(),
            self.start_cursor
                .clone()
                .map(Value::String)
                .unwrap_or(Value::Null),
        );
        map.insert(
            "endCursor".into(),
            self.end_cursor
                .clone()
                .map(Value::String)
                .unwrap_or(Value::Null),
        );
        Value::Object(map)
    }
}

/// Read `meta.windowId` or `meta.window.windowId`.
pub fn window_id_of(frame: &Frame) -> Option<&str> {
    let meta = frame.get("meta")?.as_object()?;
    if let Some(window_id) = meta.get("windowId").and_then(Value::as_str) {
        return Some(window_id);
    }
    meta.get("window")?.as_object()?.get("windowId")?.as_str()
}

/// Read `meta.endCursor` or `meta.window.endCursor`.
pub fn end_cursor_of(frame: &Frame) -> Option<&str> {
    let meta = frame.get("meta")?.as_object()?;
    if let Some(end_cursor) = meta.get("endCursor").and_then(Value::as_str) {
        return Some(end_cursor);
    }
    meta.get("window")?.as_object()?.get("endCursor")?.as_str()
}

/// Normalize the `windows` object of a `subscribed` / `params_updated` control.
pub fn normalize_windows(windows: Option<&Value>) -> BTreeMap<String, AckWindow> {
    let mut out = BTreeMap::new();
    let Some(map) = windows.and_then(Value::as_object) else {
        return out;
    };
    for (topic, value) in map {
        if let Some(window) = AckWindow::from_value(value) {
            out.insert(topic.clone(), window);
        }
    }
    out
}

/// Collect every string `topic` value anywhere in a control frame.
pub fn collect_topics(value: &Value) -> BTreeSet<String> {
    fn walk(value: &Value, out: &mut BTreeSet<String>) {
        match value {
            Value::Array(items) => {
                for item in items {
                    walk(item, out);
                }
            }
            Value::Object(map) => {
                if let Some(topic) = map.get("topic").and_then(Value::as_str) {
                    out.insert(topic.to_string());
                }
                for child in map.values() {
                    walk(child, out);
                }
            }
            _ => {}
        }
    }
    let mut out = BTreeSet::new();
    walk(value, &mut out);
    out
}

/// Template matching for topic ids such as `token:*:*:swaps` or `token:{chain}`.
pub fn topic_matches(template: &str, topic: &str) -> bool {
    if template == topic {
        return true;
    }
    let template_parts: Vec<&str> = template.split(':').collect();
    let topic_parts: Vec<&str> = topic.split(':').collect();
    if template_parts.len() != topic_parts.len() {
        return false;
    }
    template_parts
        .iter()
        .zip(topic_parts.iter())
        .all(|(expected, actual)| {
            *expected == "*"
                || (expected.starts_with('{') && expected.ends_with('}'))
                || expected == actual
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_window_shapes() {
        let direct: Frame = json!({"meta": {"windowId": "w1", "endCursor": "c1"}})
            .as_object()
            .unwrap()
            .clone();
        let nested: Frame = json!({"meta": {"window": {"windowId": "w2", "endCursor": "c2"}}})
            .as_object()
            .unwrap()
            .clone();
        assert_eq!(window_id_of(&direct), Some("w1"));
        assert_eq!(end_cursor_of(&direct), Some("c1"));
        assert_eq!(window_id_of(&nested), Some("w2"));
        assert_eq!(end_cursor_of(&nested), Some("c2"));
    }

    #[test]
    fn matches_topic_templates() {
        assert!(topic_matches("token:*:*:swaps", "token:SOL:A:swaps"));
        assert!(topic_matches(
            "token:{chain}:{address}:holders",
            "token:SOL:A:holders"
        ));
        assert!(!topic_matches("token:*:*:swaps", "token:SOL:swaps"));
        assert!(!topic_matches("scanner:tokens", "scanner:trenches"));
    }
}
