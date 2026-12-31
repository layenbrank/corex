//! Step 级 expect、条件 retry、PermissionDenied 不可吞。

use async_trait::async_trait;
use corex_core::{
    Action, ActionError, ActionMeta, Bucket, ExecutionContext, HashMapStore, ParamSchema,
    PermissionSet, RuntimeConfig, SchemaType, Value,
};
use corex_engine::{Directive, Pipeline};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

struct Flaky {
    hits: Arc<AtomicU32>,
    fail_times: u32,
    code: &'static str,
}

#[async_trait]
impl Action for Flaky {
    fn permissions(&self) -> PermissionSet {
        PermissionSet::NONE
    }

    fn meta(&self) -> ActionMeta {
        ActionMeta::new("test.flaky", "flaky", "flaky", Bucket::Logic)
    }

    async fn execute(
        &self,
        _params: Value,
        _ctx: &mut ExecutionContext,
    ) -> Result<Value, ActionError> {
        let n = self.hits.fetch_add(1, Ordering::SeqCst) + 1;
        if n <= self.fail_times {
            Err(ActionError::ui(self.code, "boom"))
        } else {
            Ok(Value::Bool(true))
        }
    }
}

struct Deny;

#[async_trait]
impl Action for Deny {
    fn permissions(&self) -> PermissionSet {
        PermissionSet::NONE
    }

    fn meta(&self) -> ActionMeta {
        ActionMeta::new("test.deny", "deny", "deny", Bucket::Logic)
    }

    async fn execute(
        &self,
        _params: Value,
        _ctx: &mut ExecutionContext,
    ) -> Result<Value, ActionError> {
        Err(ActionError::PermissionDenied("nope".into()))
    }
}

struct Flag {
    on: Arc<AtomicU32>,
}

#[async_trait]
impl Action for Flag {
    fn permissions(&self) -> PermissionSet {
        PermissionSet::UI
    }

    fn meta(&self) -> ActionMeta {
        ActionMeta::new("ui.element.exists", "exists", "exists", Bucket::Ui).with_params(vec![
            ParamSchema::new("name", SchemaType::Str, false),
            ParamSchema::new("timeout_ms", SchemaType::Int, false),
        ])
    }

    async fn execute(
        &self,
        _params: Value,
        _ctx: &mut ExecutionContext,
    ) -> Result<Value, ActionError> {
        let found = self.on.load(Ordering::SeqCst) > 0;
        Ok(Value::Map(std::collections::BTreeMap::from([(
            "found".into(),
            Value::Bool(found),
        )])))
    }
}

struct SideEffect {
    hits: Arc<AtomicU32>,
}

#[async_trait]
impl Action for SideEffect {
    fn permissions(&self) -> PermissionSet {
        PermissionSet::NONE
    }

    fn meta(&self) -> ActionMeta {
        ActionMeta::new("ui.key", "key", "key", Bucket::Ui)
    }

    async fn execute(
        &self,
        _params: Value,
        _ctx: &mut ExecutionContext,
    ) -> Result<Value, ActionError> {
        self.hits.fetch_add(1, Ordering::SeqCst);
        Err(ActionError::ui("ui_not_clickable", "boom"))
    }
}

struct Arm {
    on: Arc<AtomicU32>,
}

#[async_trait]
impl Action for Arm {
    fn permissions(&self) -> PermissionSet {
        PermissionSet::NONE
    }

    fn meta(&self) -> ActionMeta {
        ActionMeta::new("test.arm", "arm", "arm", Bucket::Logic)
    }

    async fn execute(
        &self,
        _params: Value,
        _ctx: &mut ExecutionContext,
    ) -> Result<Value, ActionError> {
        self.on.store(1, Ordering::SeqCst);
        Ok(Value::Bool(true))
    }
}

fn pipeline_with(store: HashMapStore) -> Pipeline {
    Pipeline::new(Arc::new(store))
}

#[tokio::test]
async fn retry_hits_matching_error_code() {
    let hits = Arc::new(AtomicU32::new(0));
    let mut store = HashMapStore::new();
    store.register(Arc::new(Flaky {
        hits: hits.clone(),
        fail_times: 1,
        code: "ui_sync_timeout",
    }));
    let directive = Directive::from_json_str(
        r#"{
          "name": "retry-hit",
          "steps": [{
            "id": "a",
            "action": "test.flaky",
            "retry": { "max_attempts": 3, "backoff_ms": 1, "on_error_codes": ["ui_sync_timeout"] }
          }]
        }"#,
    )
    .unwrap();
    pipeline_with(store)
        .execute(&directive, ExecutionContext::new(RuntimeConfig::default()))
        .await
        .unwrap();
    assert_eq!(hits.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn retry_skips_unlisted_error_code() {
    let hits = Arc::new(AtomicU32::new(0));
    let mut store = HashMapStore::new();
    store.register(Arc::new(Flaky {
        hits: hits.clone(),
        fail_times: 3,
        code: "ui_not_clickable",
    }));
    let directive = Directive::from_json_str(
        r#"{
          "name": "retry-skip",
          "steps": [{
            "id": "a",
            "action": "test.flaky",
            "retry": { "max_attempts": 4, "backoff_ms": 1, "on_error_codes": ["ui_sync_timeout"] }
          }]
        }"#,
    )
    .unwrap();
    let err = pipeline_with(store)
        .execute(&directive, ExecutionContext::new(RuntimeConfig::default()))
        .await
        .unwrap_err();
    assert!(err.to_string().contains("ui_not_clickable"), "{err}");
    assert_eq!(hits.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn permission_denied_is_never_retried_or_continued() {
    let mut store = HashMapStore::new();
    store.register(Arc::new(Deny));
    let directive = Directive::from_json_str(
        r#"{
          "name": "deny",
          "steps": [{
            "id": "a",
            "action": "test.deny",
            "retry": { "max_attempts": 5, "backoff_ms": 1 },
            "on_error": "continue"
          }]
        }"#,
    )
    .unwrap();
    let err = pipeline_with(store)
        .execute(&directive, ExecutionContext::new(RuntimeConfig::default()))
        .await
        .unwrap_err();
    assert!(err.is_permission_denied(), "{err}");
}

#[tokio::test]
async fn expect_succeeds_when_condition_holds() {
    let flag = Arc::new(AtomicU32::new(0));
    let mut store = HashMapStore::new();
    store.register(Arc::new(Arm { on: flag.clone() }));
    store.register(Arc::new(Flag { on: flag }));
    let directive = Directive::from_json_str(
        r#"{
          "name": "expect-ok",
          "permissions": { "ui": true },
          "steps": [{
            "id": "a",
            "action": "test.arm",
            "expect": {
              "timeout_ms": 1000,
              "poll_interval_ms": 50,
              "element": { "name": "Ready", "state": "present" }
            }
          }]
        }"#,
    )
    .unwrap();
    pipeline_with(store)
        .execute(&directive, ExecutionContext::new(RuntimeConfig::default()))
        .await
        .unwrap();
}

#[tokio::test]
async fn expect_times_out() {
    let flag = Arc::new(AtomicU32::new(0));
    let mut store = HashMapStore::new();
    store.register(Arc::new(Arm { on: flag.clone() }));
    store.register(Arc::new(Flag { on: flag }));
    let directive = Directive::from_json_str(
        r#"{
          "name": "expect-timeout",
          "permissions": { "ui": true },
          "steps": [{
            "id": "a",
            "action": "test.arm",
            "expect": {
              "timeout_ms": 200,
              "poll_interval_ms": 50,
              "element": { "name": "Missing", "state": "absent" }
            }
          }]
        }"#,
    )
    .unwrap();
    // Arm sets flag=1, so exists returns found=true; absent never holds.
    let err = pipeline_with(store)
        .execute(&directive, ExecutionContext::new(RuntimeConfig::default()))
        .await
        .unwrap_err();
    assert!(
        err.to_string().contains("ui_sync_timeout") || err.to_string().contains("expect"),
        "{err}"
    );
}

#[tokio::test]
async fn side_effect_action_is_not_retried() {
    let hits = Arc::new(AtomicU32::new(0));
    let mut store = HashMapStore::new();
    store.register(Arc::new(SideEffect { hits: hits.clone() }));
    let directive = Directive::from_json_str(
        r#"{
          "name": "side-effect",
          "steps": [{
            "id": "a",
            "action": "ui.key",
            "retry": { "max_attempts": 4, "backoff_ms": 1 }
          }]
        }"#,
    )
    .unwrap();
    let err = pipeline_with(store)
        .execute(&directive, ExecutionContext::new(RuntimeConfig::default()))
        .await
        .unwrap_err();
    assert!(err.to_string().contains("ui_not_clickable"), "{err}");
    assert_eq!(hits.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn expect_timeout_follows_ui_profile() {
    let flag = Arc::new(AtomicU32::new(0));
    let mut store = HashMapStore::new();
    store.register(Arc::new(Arm { on: flag.clone() }));
    store.register(Arc::new(Flag { on: flag }));
    let directive = Directive::from_json_str(
        r#"{
          "name": "expect-scale",
          "permissions": { "ui": true },
          "steps": [{
            "id": "a",
            "action": "test.arm",
            "expect": {
              "timeout_ms": 200,
              "poll_interval_ms": 40,
              "element": { "name": "Missing", "state": "absent" }
            }
          }]
        }"#,
    )
    .unwrap();
    let mut fast = RuntimeConfig::default();
    fast.ui_profile("fast", corex_core::UiProfileOverrides::default());
    let t0 = std::time::Instant::now();
    let _ = pipeline_with(store)
        .execute(&directive, ExecutionContext::new(fast))
        .await
        .unwrap_err();
    let elapsed = t0.elapsed().as_millis();
    // fast = 0.6x，200ms → 120ms；留出调度余量，但必须短于未缩放的 200ms 窗口的上沿。
    assert!(elapsed >= 80, "fast expect 过早结束: {elapsed}ms");
    assert!(elapsed < 180, "fast expect 未按 0.6x 缩短: {elapsed}ms");
}

#[test]
fn retry_integer_still_parses() {
    let d = Directive::from_json_str(
        r#"{ "name": "legacy", "steps": [{ "id": "a", "action": "test.flaky", "retry": 2 }] }"#,
    )
    .unwrap();
    match &d.steps[0] {
        corex_engine::Step::Action(s) => {
            assert_eq!(s.retry.as_ref().unwrap().extra_attempts(), 2);
        }
        other => panic!("{other:?}"),
    }
}
