#[test]
fn nested_raw_values_are_rejected() {
    let mut nested = "1".to_string();
    for _ in 0..2 {
        let text = format!("{}{nested}{}", "[".repeat(120), "]".repeat(120))
            .replace('\\', "\\u005c")
            .replace('"', "\\u0022");
        nested = format!(r#"{{"$serde_json::private::RawValue":"{text}"}}"#);
    }

    assert!(serde_json::from_str::<serde_json::Value>(&nested).is_err());
}
