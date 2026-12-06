//! The native and stdio adapters use only this public Rust surface.
use symphony_factory::Factory;

#[test]
fn renderer_contract_is_json_without_sqlite_types() {
    let mut factory: Factory = Factory::open(":memory:").unwrap();
    let result: Result<String, String> = factory.execute(r#"{"version":1,"op":"list"}"#);
    let value: serde_json::Value = serde_json::from_str(&result.unwrap()).unwrap();
    assert_eq!(value["version"], 1);
    assert_eq!(value["tasks"], serde_json::json!([]));
    assert_eq!(value["factory"].as_str().unwrap().len(), 32);
}
