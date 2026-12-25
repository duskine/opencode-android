use opencode_core::dispatch::Dispatcher;
use opencode_core::permissions::{Effect, Ruleset};

#[test]
fn read_file_tool_works() {
    let d = Dispatcher::new();
    let tmp = std::env::temp_dir().join("oc_test.txt");
    std::fs::write(&tmp, "hello").unwrap();
    let out = d.run("read_file", tmp.to_str().unwrap()).unwrap();
    assert_eq!(out, "hello");
    let _ = std::fs::remove_file(&tmp);
}

#[test]
fn permission_deny_blocks() {
    let mut rules = Ruleset::default();
    rules.set("shell", Effect::Deny);
    let d = Dispatcher::with_rules(rules);
    assert!(d.run("shell", "echo hi").is_err());
}

#[test]
fn list_tools_nonempty() {
    let d = Dispatcher::new();
    assert!(!d.tool_names().is_empty());
}

#[test]
fn model_ref_parse() {
    use opencode_core::model::ModelRef;
    let m = ModelRef::from_str("openai/gpt-4.1-mini").unwrap();
    assert_eq!(m.provider, "openai");
    assert_eq!(m.model, "gpt-4.1-mini");
}

#[test]
fn compaction_triggers() {
    use opencode_core::compaction;
    assert!(compaction::should_compact(900, 1000));
    assert!(!compaction::should_compact(100, 1000));
}

#[test]
fn permissions_default_ask() {
    use opencode_core::permissions::{Effect, Ruleset};
    let r = Ruleset::default();
    assert_eq!(r.effect_for("anything"), Effect::Ask);
}

#[test]
fn sessions_create_list() {
    use opencode_core::sessions::Sessions;
    use opencode_core::store::Store;
    let store = Store::in_memory().unwrap();
    let s = Sessions::new(store);
    s.create("id1", "/tmp").unwrap();
    let list = s.list().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].id, "id1");
}