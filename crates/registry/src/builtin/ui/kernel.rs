//! 共用的 UI 自动化 selector / 同步原语（与平台无关）。

use corex_core::{ActionError, ExecutionContext, Value};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitState {
    Present,
    Absent,
    Enabled,
}

impl WaitState {
    pub fn parse(s: &str) -> Result<Self, ActionError> {
        match s.trim().to_ascii_lowercase().as_str() {
            "present" | "" => Ok(WaitState::Present),
            "absent" => Ok(WaitState::Absent),
            "enabled" => Ok(WaitState::Enabled),
            other => Err(ActionError::InvalidParams(format!(
                "未知 state: {other}（present|absent|enabled）"
            ))),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct WindowQuery {
    pub title_contains: Option<String>,
    pub title_excludes: Vec<String>,
    pub class_name: Option<String>,
    pub visible_only: bool,
    pub prefer_largest: bool,
    pub hwnd: Option<i64>,
}

#[derive(Debug, Clone, Default)]
pub struct ElementSelector {
    pub name: Option<String>,
    pub name_contains: Option<String>,
    pub automation_id: Option<String>,
    pub control_type: Option<String>,
    pub class: Option<String>,
    pub depth: u32,
}

impl ElementSelector {
    pub fn from_map(map: &BTreeMap<String, Value>) -> Result<Self, ActionError> {
        Ok(Self {
            name: opt_str(map, "name"),
            name_contains: opt_str(map, "name_contains"),
            automation_id: opt_str(map, "automation_id"),
            control_type: opt_str(map, "control_type"),
            class: opt_str(map, "class"),
            depth: map
                .get("depth")
                .and_then(|v| v.as_i64())
                .unwrap_or(12)
                .clamp(1, 20) as u32,
        })
    }

    pub fn hint(&self) -> String {
        if let Some(aid) = &self.automation_id {
            return format!("automation_id={aid}");
        }
        if let Some(n) = &self.name {
            return format!("name={n}");
        }
        if let Some(n) = &self.name_contains {
            return format!("name_contains={n}");
        }
        if let Some(ct) = &self.control_type {
            return format!("control_type={ct}");
        }
        "selector".into()
    }
}

/// 从参数里解析窗口查询与可选的显式 hwnd；缺省时回退到 ui_session 范围。
pub fn window_query_from_params(
    map: &BTreeMap<String, Value>,
    ctx: &ExecutionContext,
) -> Result<WindowQuery, ActionError> {
    let mut q = WindowQuery {
        title_contains: opt_str(map, "title_contains"),
        class_name: opt_str(map, "class_name"),
        visible_only: map
            .get("visible_only")
            .and_then(|v| v.as_bool())
            .unwrap_or(true),
        prefer_largest: map
            .get("prefer_largest")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        ..Default::default()
    };
    if let Some(excludes) = map.get("title_excludes").and_then(|v| v.as_array()) {
        q.title_excludes = excludes
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect();
    }
    q.hwnd = map.get("hwnd").and_then(|v| v.as_i64());
    if q.hwnd.is_none() && !q.prefer_largest {
        q.hwnd = ctx.ui_session.scope_hwnd;
    }
    if q.title_contains.is_none()
        && q.hwnd.is_none()
        && let Some(title) = &ctx.ui_session.scope_title
    {
        q.title_contains = Some(title.clone());
    }
    Ok(q)
}

/// 扁平参数，或 `selectors: [{...}, ...]` 回退链（长度由运行时限制）。
pub fn selector_chain_from_params(
    map: &BTreeMap<String, Value>,
    max_chain: usize,
) -> Result<Vec<ElementSelector>, ActionError> {
    if let Some(selectors) = map.get("selectors").and_then(|v| v.as_array()) {
        if selectors.is_empty() {
            return Err(ActionError::InvalidParams("selectors 不能为空".into()));
        }
        if selectors.len() > max_chain {
            return Err(ActionError::InvalidParams(format!(
                "selectors 最多 {max_chain} 条（可在 [runtime] 调整 ui_selector_depth / ui_profile）"
            )));
        }
        let mut out = Vec::with_capacity(selectors.len());
        for item in selectors {
            let m = item
                .as_map()
                .ok_or_else(|| ActionError::InvalidParams("selectors[] 每项必须为 map".into()))?;
            out.push(ElementSelector::from_map(m)?);
        }
        return Ok(out);
    }
    let sel = ElementSelector::from_map(map)?;
    if sel.name.is_none()
        && sel.name_contains.is_none()
        && sel.automation_id.is_none()
        && sel.control_type.is_none()
    {
        return Err(ActionError::MissingParam(
            "name|name_contains|automation_id|control_type|selectors".into(),
        ));
    }
    Ok(vec![sel])
}

/// `ref` 优先：从当前快照还原选择器；否则走普通 selector 链。
pub fn selector_chain_or_ref(
    map: &BTreeMap<String, Value>,
    ctx: &ExecutionContext,
    max_chain: usize,
) -> Result<Vec<ElementSelector>, ActionError> {
    if let Some(snap_ref) = map.get("ref").and_then(|v| v.as_str()) {
        let target = ctx.ui_snapshot_ref(snap_ref)?;
        return Ok(vec![ElementSelector {
            name: target.name.clone(),
            name_contains: None,
            automation_id: target.automation_id.clone(),
            control_type: target.control_type.clone(),
            class: target.class.clone(),
            depth: 12,
        }]);
    }
    selector_chain_from_params(map, max_chain)
}

pub fn wait_state_from_params(map: &BTreeMap<String, Value>) -> Result<WaitState, ActionError> {
    match map.get("state").and_then(|v| v.as_str()) {
        None => Ok(WaitState::Present),
        Some(s) => WaitState::parse(s),
    }
}

pub fn poll_interval_ms(map: &BTreeMap<String, Value>, default: u64) -> u64 {
    map.get("poll_interval_ms")
        .and_then(|v| v.as_i64())
        .unwrap_or(default as i64)
        .max(50) as u64
}

pub fn opt_bool(map: &BTreeMap<String, Value>, key: &str, default: bool) -> bool {
    map.get(key).and_then(|v| v.as_bool()).unwrap_or(default)
}

fn opt_str(map: &BTreeMap<String, Value>, key: &str) -> Option<String> {
    map.get(key).and_then(|v| v.as_str()).map(|s| s.to_string())
}

/// 建议的 selector 回退链（AutomationId → name+type → name → class+type → control_type）。
pub fn suggest_selectors(
    automation_id: Option<&str>,
    name: Option<&str>,
    class: Option<&str>,
    control_type: Option<&str>,
) -> Vec<ElementSelector> {
    let mut out = Vec::new();
    let ct = control_type.map(|s| s.to_string());
    if let Some(aid) = automation_id.filter(|s| !s.is_empty()) {
        out.push(ElementSelector {
            automation_id: Some(aid.to_string()),
            control_type: ct.clone(),
            depth: 12,
            ..Default::default()
        });
    }
    if let Some(n) = name.filter(|s| !s.is_empty()) {
        if let Some(ref ct_val) = ct {
            out.push(ElementSelector {
                name: Some(n.to_string()),
                control_type: Some(ct_val.clone()),
                depth: 12,
                ..Default::default()
            });
        }
        out.push(ElementSelector {
            name: Some(n.to_string()),
            depth: 12,
            ..Default::default()
        });
    }
    if let Some(c) = class.filter(|s| !s.is_empty())
        && let Some(ref ct_val) = ct
    {
        out.push(ElementSelector {
            class: Some(c.to_string()),
            control_type: Some(ct_val.clone()),
            depth: 12,
            ..Default::default()
        });
    }
    if out.is_empty()
        && let Some(ref ct_val) = ct
    {
        out.push(ElementSelector {
            control_type: Some(ct_val.clone()),
            depth: 12,
            ..Default::default()
        });
    }
    out
}

/// 探测命令必须显式给 `--hwnd` 或 `--title`（不回退到会话范围）。
pub fn probe_scope_explicit(map: &BTreeMap<String, Value>) -> Result<(), ActionError> {
    let has_hwnd = map.get("hwnd").and_then(|v| v.as_i64()).is_some();
    let has_title = map
        .get("title_contains")
        .and_then(|v| v.as_str())
        .is_some_and(|s| !s.is_empty());
    if has_hwnd || has_title {
        Ok(())
    } else {
        Err(ActionError::ui(
            "ui_scope_required",
            "需要 --hwnd 或 --title 指定目标窗口",
        ))
    }
}

fn node_key(map: &BTreeMap<String, Value>) -> String {
    let name = map.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let aid = map
        .get("automation_id")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let ct = map
        .get("control_type")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    // 把 bounds 算进去，避免同名兄弟节点被合并成一个 TreeNode。
    let bounds = map
        .get("bounds")
        .and_then(|v| v.as_map())
        .map(|b| {
            let x = b.get("x").and_then(|v| v.as_i64()).unwrap_or(0);
            let y = b.get("y").and_then(|v| v.as_i64()).unwrap_or(0);
            let w = b.get("width").and_then(|v| v.as_i64()).unwrap_or(0);
            let h = b.get("height").and_then(|v| v.as_i64()).unwrap_or(0);
            format!("{x}:{y}:{w}:{h}")
        })
        .unwrap_or_default();
    format!("{ct}:{aid}:{name}:{bounds}")
}

/// 由带 `ancestors` 的扁平元素 map 构建嵌套树 JSON。
pub fn elements_flat_to_tree(elements: &[BTreeMap<String, Value>]) -> Value {
    use std::collections::BTreeMap as Map;

    #[derive(Default)]
    struct TreeNode {
        fields: BTreeMap<String, Value>,
        children: Map<String, TreeNode>,
    }

    impl TreeNode {
        fn to_value(&self) -> Value {
            let mut m = self.fields.clone();
            if !self.children.is_empty() {
                let kids: Vec<Value> = self.children.values().map(|c| c.to_value()).collect();
                m.insert("children".into(), Value::Array(kids));
            }
            Value::Map(m)
        }
    }

    let mut root = TreeNode::default();
    for el in elements {
        let mut path: Vec<BTreeMap<String, Value>> = el
            .get("ancestors")
            .and_then(|v| v.as_array())
            .map(|ancestors| {
                ancestors
                    .iter()
                    .filter_map(|v| v.as_map().cloned())
                    .collect()
            })
            .unwrap_or_default();
        let mut leaf = el.clone();
        leaf.remove("ancestors");
        path.push(leaf);

        let mut cursor = &mut root;
        for seg in path {
            let key = node_key(&seg);
            cursor = cursor.children.entry(key).or_default();
            if cursor.fields.is_empty() {
                cursor.fields = seg;
            }
        }
    }

    if root.children.is_empty() {
        Value::Map(BTreeMap::new())
    } else if root.children.len() == 1 {
        root.children.values().next().unwrap().to_value()
    } else {
        Value::Array(root.children.values().map(|c| c.to_value()).collect())
    }
}

/// 指令 `selectors` 的 JSON 片段。
pub fn selector_chain_to_json(chain: &[ElementSelector]) -> String {
    let items: Vec<serde_json::Value> = chain
        .iter()
        .map(|sel| {
            let mut obj = serde_json::Map::new();
            if let Some(aid) = &sel.automation_id {
                obj.insert("automation_id".into(), serde_json::json!(aid));
            }
            if let Some(n) = &sel.name {
                obj.insert("name".into(), serde_json::json!(n));
            }
            if let Some(n) = &sel.name_contains {
                obj.insert("name_contains".into(), serde_json::json!(n));
            }
            if let Some(ct) = &sel.control_type {
                obj.insert("control_type".into(), serde_json::json!(ct));
            }
            if let Some(c) = &sel.class {
                obj.insert("class".into(), serde_json::json!(c));
            }
            serde_json::Value::Object(obj)
        })
        .collect();
    serde_json::json!({ "selectors": items }).to_string()
}

/// 该动作 id 是否被 `[plugins].disabled` 屏蔽（插件名或完整 id）。
pub fn probe_plugin_disabled(plugins: &corex_core::PluginConfig, action_id: &str) -> bool {
    let plugin = action_id.split('.').next().unwrap_or(action_id);
    plugins
        .disabled
        .iter()
        .any(|d| d == plugin || d == action_id)
}

/// 该动作 id 是否被 `[plugins].disabled_actions` 屏蔽。
pub fn probe_action_denied(plugins: &corex_core::PluginConfig, action_id: &str) -> bool {
    plugins.disabled_actions.iter().any(|d| d == action_id)
}

#[cfg(test)]
mod suggest_tests {
    use super::*;

    #[test]
    fn suggest_prefers_automation_id() {
        let chain = suggest_selectors(Some("btnOk"), Some("OK"), None, Some("button"));
        assert!(!chain.is_empty());
        assert_eq!(chain[0].automation_id.as_deref(), Some("btnOk"));
    }

    #[test]
    fn suggest_includes_class_fallback() {
        let chain = suggest_selectors(None, None, Some("Edit"), Some("edit"));
        assert!(chain.iter().any(|s| s.class.as_deref() == Some("Edit")));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use corex_core::SELECTOR_DEPTH;

    #[test]
    fn selector_chain_from_flat_params() {
        let mut m = BTreeMap::new();
        m.insert("name".into(), Value::Str("进入微信".into()));
        m.insert("control_type".into(), Value::Str("Button".into()));
        let chain = selector_chain_from_params(&m, SELECTOR_DEPTH).unwrap();
        assert_eq!(chain.len(), 1);
        assert_eq!(chain[0].name.as_deref(), Some("进入微信"));
    }

    #[test]
    fn selector_chain_rejects_empty() {
        let mut m = BTreeMap::new();
        m.insert("selectors".into(), Value::Array(vec![]));
        assert!(selector_chain_from_params(&m, SELECTOR_DEPTH).is_err());
    }

    #[test]
    fn selector_chain_respects_runtime_cap() {
        let mut m = BTreeMap::new();
        m.insert(
            "selectors".into(),
            Value::Array(vec![
                Value::Map(BTreeMap::from([("name".into(), Value::Str("a".into()))])),
                Value::Map(BTreeMap::from([("name".into(), Value::Str("b".into()))])),
                Value::Map(BTreeMap::from([("name".into(), Value::Str("c".into()))])),
            ]),
        );
        assert!(selector_chain_from_params(&m, 2).is_err());
        assert_eq!(selector_chain_from_params(&m, 3).unwrap().len(), 3);
    }

    #[test]
    fn prefer_largest_ignores_session_hwnd() {
        use corex_core::ExecutionContext;
        let mut ctx = ExecutionContext::default();
        ctx.set_ui_scope(12345, Some("微信".into()));
        let mut m = BTreeMap::new();
        m.insert("prefer_largest".into(), Value::Bool(true));
        let q = window_query_from_params(&m, &ctx).unwrap();
        assert!(q.hwnd.is_none());
        assert_eq!(q.title_contains.as_deref(), Some("微信"));
        assert!(q.prefer_largest);
    }

    #[test]
    fn probe_scope_requires_explicit_hwnd_or_title() {
        let m = BTreeMap::new();
        assert!(probe_scope_explicit(&m).is_err());
        let mut m2 = BTreeMap::new();
        m2.insert("hwnd".into(), Value::Int(1));
        assert!(probe_scope_explicit(&m2).is_ok());
    }

    #[test]
    fn flat_to_tree_builds_hierarchy() {
        let mut parent = BTreeMap::new();
        parent.insert("name".into(), Value::Str("Pane".into()));
        parent.insert("control_type".into(), Value::Str("pane".into()));
        let mut child = BTreeMap::new();
        child.insert("name".into(), Value::Str("OK".into()));
        child.insert("control_type".into(), Value::Str("button".into()));
        child.insert("ancestors".into(), Value::Array(vec![Value::Map(parent)]));
        let tree = elements_flat_to_tree(&[child]);
        let json = tree.to_json();
        assert!(json.get("children").is_some() || json.get("name").is_some());
    }

    #[test]
    fn flat_to_tree_keeps_same_name_siblings_with_bounds() {
        let mut parent = BTreeMap::new();
        parent.insert("name".into(), Value::Str("Pane".into()));
        parent.insert("control_type".into(), Value::Str("pane".into()));

        let mut a = BTreeMap::new();
        a.insert("name".into(), Value::Str("Item".into()));
        a.insert("control_type".into(), Value::Str("listitem".into()));
        a.insert(
            "bounds".into(),
            Value::Map(BTreeMap::from([
                ("x".into(), Value::Int(0)),
                ("y".into(), Value::Int(0)),
                ("width".into(), Value::Int(10)),
                ("height".into(), Value::Int(10)),
            ])),
        );
        a.insert(
            "ancestors".into(),
            Value::Array(vec![Value::Map(parent.clone())]),
        );

        let mut b = BTreeMap::new();
        b.insert("name".into(), Value::Str("Item".into()));
        b.insert("control_type".into(), Value::Str("listitem".into()));
        b.insert(
            "bounds".into(),
            Value::Map(BTreeMap::from([
                ("x".into(), Value::Int(20)),
                ("y".into(), Value::Int(0)),
                ("width".into(), Value::Int(10)),
                ("height".into(), Value::Int(10)),
            ])),
        );
        b.insert("ancestors".into(), Value::Array(vec![Value::Map(parent)]));

        let tree = elements_flat_to_tree(&[a, b]);
        let json = tree.to_json();
        let kids = json
            .get("children")
            .and_then(|c| c.as_array())
            .expect("siblings under parent");
        assert_eq!(kids.len(), 2);
    }

    #[test]
    fn probe_plugin_disabled_matches_plugin_or_id() {
        let plugins = corex_core::PluginConfig {
            disabled: vec!["ui".into()],
            ..Default::default()
        };
        assert!(probe_plugin_disabled(&plugins, "ui.element.list"));
        assert!(probe_plugin_disabled(&plugins, "ui.window.desktop"));
        let plugins2 = corex_core::PluginConfig {
            disabled: vec!["ui.element.inspect".into()],
            ..Default::default()
        };
        assert!(probe_plugin_disabled(&plugins2, "ui.element.inspect"));
        assert!(!probe_plugin_disabled(&plugins2, "ui.element.point"));
    }

    #[test]
    fn stale_ref_without_snapshot() {
        let ctx = ExecutionContext::default();
        let err = ctx.ui_snapshot_ref("e1").unwrap_err();
        assert_eq!(err.ui_code(), Some("ui_stale_ref"));
    }

    #[test]
    fn snapshot_ref_round_trip() {
        let mut ctx = ExecutionContext::default();
        let mut refs = std::collections::HashMap::new();
        refs.insert(
            "e1".into(),
            corex_core::UiSnapTarget {
                name: Some("OK".into()),
                control_type: Some("button".into()),
                ..Default::default()
            },
        );
        let id = ctx.replace_ui_snapshot(refs);
        assert_eq!(id, 1);
        let map = BTreeMap::from([("ref".into(), Value::Str("e1".into()))]);
        let chain = selector_chain_or_ref(&map, &ctx, 8).unwrap();
        assert_eq!(chain[0].name.as_deref(), Some("OK"));
        let stale = BTreeMap::from([("ref".into(), Value::Str("e9".into()))]);
        let err = selector_chain_or_ref(&stale, &ctx, 8).unwrap_err();
        assert_eq!(err.ui_code(), Some("ui_stale_ref"));
    }
}
