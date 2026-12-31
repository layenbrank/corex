# Findings: Corex v15

## 存储
- v15 指令只存在 `corex.db`；对外 JSON。
- `config/corex.toml` 保持 TOML。
- `[directives]` 只剩 `seed`。

## 引擎
- `retry` 兼容整数与对象；默认不重试。
- `PermissionDenied` 不重试、不被 continue/skip 吞掉。
- `expect` 在动作成功后轮询。
- `ui_profile` 超时倍率：fast 0.6 / baseline 1.0 / patient 2.0。

## UI / Capture
- click safe：enabled + bounds 稳定 + ElementFromPoint。
- wait 优先 UIA 事件，低频轮询兜底。
- list 分配快照 `ref`，过期 `ui_stale_ref`。

## MCP
- 7 个 meta-tool 不变。
- 截图 / observe / UI 失败时内联 PNG，长边 ≤ 1280。
