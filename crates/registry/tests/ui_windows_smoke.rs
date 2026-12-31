//! Windows 桌面集成：记事本窗口空闲、元素快照、画面稳定。
//!
//! 无交互桌面或记事本起不来时跳过，避免无头环境误红。

#![cfg(windows)]

use corex_core::{ExecutionContext, Value};
use corex_registry::ActionRegistry;
use std::collections::BTreeMap;
use std::process::{Command, Stdio};
use std::time::Duration;

fn builtins() -> ActionRegistry {
    let mut registry = ActionRegistry::new();
    registry.register_builtins();
    registry
}

fn map(pairs: &[(&str, Value)]) -> Value {
    Value::Map(
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), v.clone()))
            .collect::<BTreeMap<_, _>>(),
    )
}

#[tokio::test]
#[ignore = "requires Windows desktop session"]
async fn notepad_idle_snapshot_and_stable() {
    let dir = tempfile::tempdir().expect("tempdir");
    let file = dir.path().join("corex-p2-smoke.txt");
    std::fs::write(&file, "corex").expect("write");
    let mut child = match Command::new("notepad.exe")
        .arg(&file)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(_) => return,
    };

    let registry = builtins();
    let mut ctx = ExecutionContext::default();
    let wait = registry.get("ui.window.wait").unwrap();
    let waited = wait
        .execute(
            map(&[
                ("title_contains", Value::Str("corex-p2-smoke".into())),
                ("timeout_ms", Value::Int(12_000)),
                ("prefer_largest", Value::Bool(true)),
            ]),
            &mut ctx,
        )
        .await;

    let Ok(win) = waited else {
        let _ = child.kill();
        return;
    };
    let hwnd = win
        .as_map()
        .and_then(|m| m.get("hwnd"))
        .and_then(|v| v.as_i64())
        .expect("hwnd");

    let idle = registry.get("ui.window.wait_idle").unwrap();
    idle.execute(
        map(&[
            ("hwnd", Value::Int(hwnd)),
            ("max_timeout_ms", Value::Int(12_000)),
            ("cpu_threshold", Value::Int(40)),
        ]),
        &mut ctx,
    )
    .await
    .expect("wait_idle");

    let list = registry.get("ui.element.list").unwrap();
    let listed = list
        .execute(
            map(&[
                ("hwnd", Value::Int(hwnd)),
                ("depth", Value::Int(4)),
                ("limit", Value::Int(20)),
            ]),
            &mut ctx,
        )
        .await
        .expect("list");
    let elements = listed
        .as_map()
        .and_then(|m| m.get("elements"))
        .and_then(|v| v.as_array())
        .expect("elements");
    assert!(!elements.is_empty(), "记事本应能列出子元素");
    let first_ref = elements[0]
        .as_map()
        .and_then(|m| m.get("ref"))
        .and_then(|v| v.as_str())
        .expect("ref");
    assert_eq!(first_ref, "e1");
    assert!(ctx.ui_snapshot_ref("e1").is_ok());

    let stale = registry.get("ui.element.click").unwrap();
    let mut fresh = ExecutionContext::default();
    let err = stale
        .execute(map(&[("ref", Value::Str("e1".into()))]), &mut fresh)
        .await
        .unwrap_err();
    assert_eq!(err.ui_code(), Some("ui_stale_ref"));

    let stable = registry.get("capture.wait_stable").unwrap();
    stable
        .execute(
            map(&[
                ("scope_hwnd", Value::Int(hwnd)),
                ("max_timeout_ms", Value::Int(5_000)),
                ("interval_ms", Value::Int(80)),
                ("threshold", Value::Float(8.0)),
                ("stable_frames", Value::Int(2)),
            ]),
            &mut ctx,
        )
        .await
        .expect("wait_stable");

    let _ = child.kill();
    let _ = child.wait();
    tokio::time::sleep(Duration::from_millis(200)).await;
}
