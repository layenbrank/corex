//! Phase 2 稳定原语：不依赖桌面窗口的契约测试。

use corex_core::{ActionError, ExecutionContext, Value};
use corex_registry::ActionRegistry;
use std::collections::BTreeMap;

fn builtins() -> ActionRegistry {
    let mut registry = ActionRegistry::new();
    registry.register_builtins();
    registry
}

#[test]
fn new_stability_actions_are_registered() {
    let registry = builtins();
    for id in [
        "ui.window.wait_idle",
        "capture.wait_stable",
        "capture.wait_match",
    ] {
        assert!(registry.contains(id), "缺少动作 {id}");
    }
}

#[tokio::test]
async fn wait_idle_requires_max_timeout() {
    let registry = builtins();
    let action = registry.get("ui.window.wait_idle").expect("wait_idle");
    let mut ctx = ExecutionContext::default();
    let err = action
        .execute(Value::Map(BTreeMap::new()), &mut ctx)
        .await
        .unwrap_err();
    assert!(
        matches!(err, ActionError::MissingParam(ref k) if k == "max_timeout_ms")
            || err.to_string().contains("Windows"),
        "{err}"
    );
}

#[tokio::test]
async fn click_with_stale_ref_fails_closed() {
    let registry = builtins();
    let action = registry.get("ui.element.click").expect("click");
    let mut ctx = ExecutionContext::default();
    let err = action
        .execute(
            Value::Map(BTreeMap::from([("ref".into(), Value::Str("e1".into()))])),
            &mut ctx,
        )
        .await
        .unwrap_err();
    #[cfg(windows)]
    assert_eq!(err.ui_code(), Some("ui_stale_ref"), "{err}");
    #[cfg(not(windows))]
    assert!(err.to_string().contains("Windows"), "{err}");
}
