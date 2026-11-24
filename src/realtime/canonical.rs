//! Canonical JSON, JSON paths, key templates, and managed-state helpers.
//!
//! Canonical JSON sorts object keys by Unicode code point, preserves array order,
//! preserves `null`, and omits missing fields. `serde_json` already stores object
//! keys in sorted order, but we normalize explicitly so the result is stable even
//! if the `preserve_order` feature is enabled by a downstream crate.

use serde_json::{Map, Value};
use std::cmp::Ordering;

/// Compare two strings by Unicode scalar values (not UTF-16 code units).
pub fn compare_code_points(left: &str, right: &str) -> Ordering {
    left.chars().cmp(right.chars())
}

/// Recursively rebuild a value with object keys sorted by code point.
pub fn sort_value(value: &Value) -> Value {
    match value {
        Value::Array(items) => Value::Array(items.iter().map(sort_value).collect()),
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort_by(|a, b| compare_code_points(a, b));
            let mut out = Map::new();
            for key in keys {
                out.insert(key.clone(), sort_value(&map[key]));
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}

/// Serialize a value as canonical JSON. Object keys are sorted recursively and
/// no insignificant whitespace is emitted.
pub fn canonical_json(value: &Value) -> String {
    serde_json::to_string(&sort_value(value)).expect("canonical JSON is always serializable")
}

/// Structural equality via canonical JSON byte equality.
pub fn deep_equal(left: &Value, right: &Value) -> bool {
    canonical_json(left) == canonical_json(right)
}

pub fn is_plain_object(value: &Value) -> bool {
    value.is_object()
}

/// Parse a JSON path. Supported grammar:
///
/// ```text
/// path    := "$"? segment*
/// segment := "." name | "[" index "]"
/// ```
///
/// A bare field name (for example `state.nextCursor`) is treated as a path
/// without the `$` root marker. Roots other than `$` are resolved by the caller.
pub fn get_path(root: &Value, path: &str) -> Option<Value> {
    get_path_ref(root, path).cloned()
}

/// Look up a path directly in a frame map without cloning the frame into a
/// temporary `Value::Object`.
pub fn get_path_in_frame<'a>(frame: &'a Map<String, Value>, path: &str) -> Option<&'a Value> {
    let mut rest = path;
    if let Some(stripped) = rest.strip_prefix('$') {
        rest = stripped;
    }
    rest = rest.strip_prefix('.').unwrap_or(rest);
    if rest.is_empty() {
        return None;
    }
    let first_end = rest.find(['.', '[']).unwrap_or(rest.len());
    let key = &rest[..first_end];
    let current = frame.get(key)?;
    if first_end == rest.len() {
        Some(current)
    } else {
        get_path_ref(current, &rest[first_end..])
    }
}

/// Borrowing path lookup used by the reducer hot path. It avoids cloning every
/// intermediate value and allocating a normalized path string.
pub fn get_path_ref<'a>(root: &'a Value, path: &str) -> Option<&'a Value> {
    if path.is_empty() {
        return None;
    }
    let mut rest = path;
    if let Some(stripped) = rest.strip_prefix('$') {
        rest = stripped;
    }
    rest = rest.strip_prefix('.').unwrap_or(rest);
    if rest.is_empty() {
        return None;
    }

    if !rest.contains('.') && !rest.contains('[') {
        if let Some(object) = root.as_object() {
            return object.get(rest);
        }
        if let Some(items) = root.as_array() {
            return rest
                .parse::<usize>()
                .ok()
                .and_then(|index| items.get(index));
        }
        return None;
    }

    let bytes = rest.as_bytes();
    let mut current = root;
    let mut index = 0usize;
    if !rest.starts_with('.') && !rest.starts_with('[') {
        let end = rest.find(['.', '[']).unwrap_or(rest.len());
        let key = &rest[..end];
        current = match current {
            Value::Object(map) => map.get(key)?,
            Value::Array(items) => items.get(key.parse::<usize>().ok()?)?,
            _ => return None,
        };
        index = end;
    }
    while index < bytes.len() {
        match bytes[index] {
            b'.' => {
                index += 1;
                let start = index;
                while index < bytes.len() && bytes[index] != b'.' && bytes[index] != b'[' {
                    index += 1;
                }
                if start == index {
                    return None;
                }
                let key = &rest[start..index];
                current = match current {
                    Value::Object(map) => map.get(key)?,
                    Value::Array(items) => items.get(key.parse::<usize>().ok()?)?,
                    _ => return None,
                };
            }
            b'[' => {
                let end = rest[index..].find(']')? + index;
                let key = &rest[index + 1..end];
                let position = key.parse::<usize>().ok()?;
                current = match current {
                    Value::Array(items) => items.get(position)?,
                    _ => return None,
                };
                index = end + 1;
            }
            _ => return None,
        }
    }
    Some(current)
}

/// Render a scalar as a key-template component.
///
/// Strings are used as-is, integers as decimal, booleans as `true` / `false`.
/// `null` and missing values are invalid. Objects and arrays use canonical JSON.
pub fn scalar_key(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::String(text) => Some(text.clone()),
        Value::Bool(flag) => Some(if *flag { "true".into() } else { "false".into() }),
        Value::Number(number) => Some(number.to_string()),
        other => Some(canonical_json(other)),
    }
}

/// Render a row key from a template.
///
/// A template without braces is shorthand for a single field path. `{{` and `}}`
/// are literal braces. A missing or null field makes the key invalid (`None`).
pub fn render_key(template: &str, row: &Value) -> Option<String> {
    if template.is_empty() {
        return None;
    }
    if !template.contains('{') {
        return scalar_key(get_path_ref(row, template)?);
    }

    let bytes = template.as_bytes();
    let mut out = String::new();
    let mut index = 0usize;
    while index < bytes.len() {
        match bytes[index] {
            b'{' if bytes.get(index + 1) == Some(&b'{') => {
                out.push('{');
                index += 2;
            }
            b'}' if bytes.get(index + 1) == Some(&b'}') => {
                out.push('}');
                index += 2;
            }
            b'{' => {
                let end = template[index + 1..].find('}')? + index + 1;
                let field = &template[index + 1..end];
                let value = get_path_ref(row, field)?;
                out.push_str(&scalar_key(value)?);
                index = end + 1;
            }
            _ => {
                let character = template[index..].chars().next()?;
                out.push(character);
                index += character.len_utf8();
            }
        }
    }
    Some(out)
}

/// The empty managed state for a rule state kind.
pub fn empty_state(kind: Option<&str>) -> Value {
    match kind {
        Some("single") | Some("none") | None => Value::Null,
        Some("collection") | Some("log") | Some("timeseries") | Some("pages") => {
            Value::Array(vec![])
        }
        Some("page") => serde_json::json!({
            "rows": [],
            "cursor": Value::Null,
            "nextCursor": Value::Null,
            "prevCursor": Value::Null,
        }),
        Some("counter") => Value::Object(Map::new()),
        _ => Value::Null,
    }
}

/// SHA-256 used for `protocolFingerprint`.
///
/// Implemented locally so the crate only depends on `serde` and `serde_json`.
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let mut message = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in message.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (index, slot) in w.iter_mut().take(16).enumerate() {
            let offset = index * 4;
            *slot = u32::from_be_bytes([
                chunk[offset],
                chunk[offset + 1],
                chunk[offset + 2],
                chunk[offset + 3],
            ]);
        }
        for index in 16..64 {
            let s0 = w[index - 15].rotate_right(7)
                ^ w[index - 15].rotate_right(18)
                ^ (w[index - 15] >> 3);
            let s1 = w[index - 2].rotate_right(17)
                ^ w[index - 2].rotate_right(19)
                ^ (w[index - 2] >> 10);
            w[index] = w[index - 16]
                .wrapping_add(s0)
                .wrapping_add(w[index - 7])
                .wrapping_add(s1);
        }

        let mut a = state[0];
        let mut b = state[1];
        let mut c = state[2];
        let mut d = state[3];
        let mut e = state[4];
        let mut f = state[5];
        let mut g = state[6];
        let mut h = state[7];

        for index in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[index])
                .wrapping_add(w[index]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
        state[5] = state[5].wrapping_add(f);
        state[6] = state[6].wrapping_add(g);
        state[7] = state[7].wrapping_add(h);
    }

    let mut out = String::with_capacity(64);
    for word in state {
        out.push_str(&format!("{word:08x}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_keys_recursively() {
        let value = serde_json::json!({"b": 1, "a": {"d": 2, "c": [{"z": 1, "y": 2}]}});
        assert_eq!(
            canonical_json(&value),
            r#"{"a":{"c":[{"y":2,"z":1}],"d":2},"b":1}"#
        );
    }

    #[test]
    fn resolves_paths_and_indices() {
        let value = serde_json::json!({"data": {"tokens": [{"id": "x"}, {"id": "y"}]}});
        assert_eq!(
            get_path(&value, "$.data.tokens")
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            get_path(&value, "$.data.tokens[1].id").unwrap(),
            Value::String("y".into())
        );
        assert_eq!(
            get_path(&value, "data.tokens[0].id").unwrap(),
            Value::String("x".into())
        );
        assert!(get_path(&value, "$.data.missing").is_none());
    }

    #[test]
    fn renders_key_templates() {
        let row = serde_json::json!({"chain": "SOL", "pairAddress": "A", "ok": true});
        assert_eq!(render_key("{chain}:{pairAddress}", &row).unwrap(), "SOL:A");
        assert_eq!(
            render_key("id", &serde_json::json!({"id": "x"})).unwrap(),
            "x"
        );
        assert_eq!(
            render_key("{{literal}}-{ok}", &row).unwrap(),
            "{literal}-true"
        );
        assert!(render_key("{missing}", &row).is_none());
    }

    #[test]
    fn sha256_matches_known_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
