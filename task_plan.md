# Task Plan: Corex v14 → v15

## Goal
SQLite-only 指令存储、高负载 UI 自动化稳定层、MCP 原生图像观察。

## Current Phase
收尾验证

## Phases

### Phase 1: SQLite-only 收敛
- [x] Directive 解析改为 JSON
- [x] 去掉 YAML 导入导出 / auto_import
- [x] 示例与测试夹具迁 JSON
- **Status:** complete

### Phase 2: UI 与视觉稳定原语
- [x] Stable + 遮挡、wait_idle、UIA 事件混合等待、快照 ref
- [x] capture.wait_stable / wait_match / wait_change
- [x] 记事本 / 微信示例去固定 ui.wait
- **Status:** complete

### Phase 3: expect + 条件 retry + ui_profile 倍率
- [x] Step.expect / 条件 retry / PermissionDenied 不可吞
- [x] ui_profile 超时倍率 + 单调时钟
- **Status:** complete

### Phase 4: MCP 内联 ImageContent
- [x] 缩放编码 + ImageContent
- [x] 集成测试
- **Status:** complete

## Crate 改动

| Crate | 变更 |
| ----- | ---- |
| corex-store | 指令只读写 `corex.db`；导入导出 JSON；`definitionJson` 仍整份存文档 |
| corex-engine | JSON 定义；`retry` 对象；`expect`；PermissionDenied 先拦；副作用动作不自动重试 |
| corex-core | 快照 ref；`ui_profile.timeout_scale` |
| corex-registry | click 稳定/遮挡、wait_idle、UIA 事件等待、capture.wait_* |
| corex-ipc | 指令文档字段 `json` |
| bins/cli, daemon | JSON / 库路径 |
| bins/mcp | invoke 内联 ImageContent |

## Schema
- `corex.db` 表结构仍为 v3：`directives.definitionJson` 存整份 JSON，不拆列。
- `schemas/directive.schema.json` 增加 `expect` 与 `RetrySpec`。
- v13 / v14 的 `definitionJson` 已是 JSON，可直接读取。
