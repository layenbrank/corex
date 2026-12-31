# Corex 文档

可组合的**指令（Directive）/ Action** 运行时。当前版本：**v15.0.0**。

按用途选文档即可；找不到时先回本页。

---

## 我想…

| 目标                             | 去哪                                                                                                        |
| -------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| 第一次跑起来                     | [guide/快速开始.md](./guide/快速开始.md)                                                                    |
| 写指令 / 传参 / 权限             | [guide/指令与输入配置.md](./guide/指令与输入配置.md)                                                        |
| 查 JSON 语法 / Action 参数       | [reference/指令JSON.md](./reference/指令JSON.md) · [reference/内置Action.md](./reference/内置Action.md)     |
| 写 cron 表达式                   | [reference/cron表达式.md](./reference/cron表达式.md)                                                        |
| 跑示例                           | [examples/directives](../examples/directives/README.md) · [examples/actions](../examples/actions/README.md) |
| 接到 Tauri / 别的应用            | [integration/接入总览.md](./integration/接入总览.md)                                                        |
| 在编辑器里写 / 跑指令            | [integration/编辑器集成.md](./integration/编辑器集成.md)                                                    |
| 让 AI 助手调用 corex（MCP）      | [integration/MCP接入指南.md](./integration/MCP接入指南.md)                                                  |
| 出问题了                         | [ops/故障排查.md](./ops/故障排查.md)                                                                        |
| 脚本要按退出码分支               | [reference/退出码与错误码.md](./reference/退出码与错误码.md)                                                |
| 配 `corex.toml`                  | [guide/运行时配置.md](./guide/运行时配置.md)                                                                |
| 了解架构 / watch·cron / 开发门禁 | [reference/架构.md](./reference/架构.md)                                                                    |
| 升级 / 回滚 corex 自身           | [reference/自更新.md](./reference/自更新.md)                                                                |
| 企业锁定 / 合规                  | [ops/企业部署.md](./ops/企业部署.md)                                                                        |
| 发版 / 写 CHANGELOG              | [ops/发布与Changelog.md](./ops/发布与Changelog.md)                                                          |
| 体积 / 冷启动基线                | [ops/性能基线.md](./ops/性能基线.md)                                                                        |
| 升级迁移                         | [changelog/破坏性变更-v15.md](./changelog/破坏性变更-v15.md)；[v14](./changelog/破坏性变更-v14.md)   |

---

## 目录（按分类）

```text
docs/
  guide/         入门与日常使用
  reference/     权威参考（JSON / Action / 架构 / IPC）
  integration/   接入与 SDK
  topics/        专题（UI、跨平台）
  ops/           企业部署与安全
  changelog/     破坏性变更
  archive/       ≤v3 历史稿（勿当现行 API）
```

### 入门 — `guide/`

| 文档                                        | 说明                     |
| ------------------------------------------- | ------------------------ |
| [快速开始](./guide/快速开始.md)             | 构建、首跑、常用命令     |
| [指令与输入配置](./guide/指令与输入配置.md) | `-i`、占位符、权限       |
| [运行时配置](./guide/运行时配置.md)         | `corex.toml`、UI profile |

### 参考 — `reference/`

| 文档                                                    | 说明                                           |
| ------------------------------------------------------- | ---------------------------------------------- |
| [指令 JSON](./reference/指令JSON.md)                    | DSL、triggers、schema                          |
| [Cron 表达式](./reference/cron表达式.md)                | tokio-cron-scheduler → croner 3 规则           |
| [内置 Action](./reference/内置Action.md)                | Action ID 与示例                               |
| [退出码与错误码](./reference/退出码与错误码.md)         | `0`/`1`/`2`/`3`、`kind()` 全表、IPC 折回规则   |
| [数据目录与状态文件](./reference/数据目录与状态文件.md) | 每个文件写在哪、谁写、何时失效                 |
| [架构](./reference/架构.md)                             | crate 布局、Supervisor、并发与调优、开发工具链 |
| [IPC 协议](./reference/IPC协议.md)                      | NDJSON 请求/响应                               |
| [自更新](./reference/自更新.md)                         | `corex update`、校验链、`[update]` 配置        |

Schema：[schemas/directive.schema.json](../schemas/directive.schema.json)

### 接入 — `integration/`

| 文档                                             | 说明                                          |
| ------------------------------------------------ | --------------------------------------------- |
| [接入总览](./integration/接入总览.md)            | CLI / Daemon / 嵌入怎么选                     |
| [IPC 接入指南](./integration/IPC接入指南.md)     | NDJSON 客户端                                 |
| [Rust 嵌入指南](./integration/Rust嵌入指南.md)   | 同进程 Pipeline                               |
| [WASM 插件开发](./integration/WASM插件开发.md)   | 动态扩展 Action                               |
| [Tauri 接入指南](./integration/Tauri接入指南.md) | sidecar `corex-daemon`                        |
| [编辑器集成](./integration/编辑器集成.md)        | schema 补全、任务、给助手用的出口（MCP 现状） |
| [MCP 接入指南](./integration/MCP接入指南.md)     | `corex-mcp`：把 Action / 指令暴露成 MCP 工具  |

### 专题 — `topics/`

| 文档                                 | 说明               |
| ------------------------------------ | ------------------ |
| [UI 自动化](./topics/UI自动化.md)    | `ui.*`、`corex ui` |
| [跨平台后端](./topics/跨平台后端.md) | 非 Windows 规划    |

### 运维与安全 — `ops/`

| 文档                                         | 说明                                                  |
| -------------------------------------------- | ----------------------------------------------------- |
| [企业部署](./ops/企业部署.md)                | 锁定配置、最小构建、CLI 边界                          |
| [发布与 Changelog](./ops/发布与Changelog.md) | tag 前 `git-cliff`、版本对齐、Publish Release         |
| [性能基线](./ops/性能基线.md)                | 发布体积与 `corex --version` 冷启动的实测值与复测方法 |
| [合规说明](./ops/合规说明.md)                | 授权与控制项                                          |
| [威胁模型](./ops/威胁模型.md)                | 高风险 Action                                         |
| [故障排查](./ops/故障排查.md)                | 按现象查原因（daemon / 权限 / 编码 / 网络）           |

### 变更 — `changelog/`

| 文档                                            | 说明                                                                        |
| ----------------------------------------------- | --------------------------------------------------------------------------- |
| [破坏性变更 v15](./changelog/破坏性变更-v15.md) | SQLite-only 指令、UI 稳定层、MCP 内联图像                              |
| [破坏性变更 v14](./changelog/破坏性变更-v14.md) | MCP 仅 meta-tool；删除摊平 action tools 与 `corex_run_directive`      |
| [破坏性变更 v13](./changelog/破坏性变更-v13.md) | 指令与执行日志搬进 `corex.db`、IPC v13、新增 `corex directive`        |
| [破坏性变更 v12](./changelog/破坏性变更-v12.md) | `list_directives` 回条目、`bucket` 有约束、子进程输出走帧              |
| [破坏性变更 v11](./changelog/破坏性变更-v11.md) | `ui.element.pick` 改名 `ui.element.inspect`，旧 id 不再注册                   |
| [破坏性变更 v10](./changelog/破坏性变更-v10.md) | `list_actions` 回目录文档、单连接多请求、错误码按错误类型给                 |
| [破坏性变更 v9](./changelog/破坏性变更-v9.md)   | 连接/执行分离（`max_jobs`）、端点发现文件、`corex actions --json`           |
| [破坏性变更 v8](./changelog/破坏性变更-v8.md)   | `category`→`bucket`、5 个配置键改名且拒绝未知键、`-i` 失误归退出码 2        |
| [破坏性变更 v7](./changelog/破坏性变更-v7.md)   | watch 计时拆成防抖门 / 节流门，新增 `debounce` / `throttle` 边沿            |
| [破坏性变更 v6](./changelog/破坏性变更-v6.md)   | `get_*`→`find_*`、`cooldown_ms` 移除、稳定错误 `kind()`、typed `AuditEntry` |
| [破坏性变更 v5](./changelog/破坏性变更-v5.md)   | Shortcut→Directive、审计字段、`find_*` API 前身                             |
| [破坏性变更 v4](./changelog/破坏性变更-v4.md)   | v3→v4 重构                                                                  |
| [archive/](./archive/)                          | ≤v3 与已 superseded 草稿                                                    |

---

## 5 分钟上手

```powershell
cargo build -p corex -p corex-daemon
corex run hello
corex run hello -i who=Corex
corex schedule
corex actions file.copy
corex validate examples/directives/hello.json

# 升级 corex 自身（见 reference/自更新.md）
corex update --check
```
