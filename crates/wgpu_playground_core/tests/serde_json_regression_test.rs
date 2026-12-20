use std::collections::HashMap;

#[test]
fn non_ascii_boolean_map_key_produces_utf8_error() {
    let error = serde_json::from_str::<HashMap<bool, i32>>(r#"{"éx":1}"#)
        .unwrap_err()
        .to_string();

    assert!(std::str::from_utf8(error.as_bytes()).is_ok());
}

#[test]
fn boolean_map_keys_still_deserialize() {
    let map = serde_json::from_str::<HashMap<bool, i32>>(r#"{"true":1,"false":2}"#).unwrap();

    assert_eq!(map.get(&true), Some(&1));
    assert_eq!(map.get(&false), Some(&2));
}
