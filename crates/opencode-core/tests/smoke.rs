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