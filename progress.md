# Progress Log

## 2026-12-30 — v15

### Done
- Phase 1：YAML 指令链路移除，JSON + corex.db
- Phase 2：稳定原语、快照 ref、视觉等待、示例改写
- Phase 3：expect / 条件 retry / ui_profile 倍率；PermissionDenied 与副作用动作不重试
- Phase 4：MCP ImageContent
- 版本 15.0.0；现行文档切到 JSON

### Verification
- `cargo test --workspace --offline --no-fail-fast`：exit 0
- `expect_retry` 8 passed；`corex-mcp` 7 passed；记事本 smoke 通过
