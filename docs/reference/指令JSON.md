# 指令 JSON（Directive，v15）

> **简体中文指南（推荐新手阅读）：** [guide/指令与输入配置.md](../guide/指令与输入配置.md) · [文档中心](../README.md)

指令（directive）是由 `corex-engine` 执行的单个 JSON 文档。权威存储是 `<数据目录>/corex.db`。

权威来源：[`crates/engine/src/definition.rs`](../../crates/engine/src/definition.rs)，解析器 [`crates/engine/src/resolver.rs`](../../crates/engine/src/resolver.rs)。
编辑器 schema：[`schemas/directive.schema.json`](../../schemas/directive.schema.json) —— 该文件**由类型生成，请勿手改**；改完
`definition.rs` / `trigger.rs` 后用以下命令重新生成（CI 会断言两者一致）：

```text
COREX_BLESS_SCHEMA=1 cargo test -p corex-engine --features schema --test directive_schema
```

### 让编辑器补全并校验指令

三条路：`corex directive new <名称> --file <目录>`（只写文件，并放一份 schema 副本）、`corex schema --write <路径>`（只落盘）、在编辑器设置里映射 schema。
各自适用场合与 VS Code / JetBrains 的具体配法见 [编辑器集成](../integration/编辑器集成.md)。

- **写库的指令**（`corex directive new <名称>`、导入、Studio 里新建）没有「同目录」，编辑器补全靠编辑器自己的 schema 映射。
- **`corex directive edit <名称>`** 是把库里的 JSON 写到 `<数据目录>/edit/<名称>.json` 再交给编辑器。

`schema` 子命令里的那份是**编译期内嵌**的副本，与仓库里的 `schemas/directive.schema.json` 同源
（CLI 不能链接 `schemars`，内嵌是唯一不引入该依赖的拿法）。

### 一条指令怎么进库

| 入口                                   | 说明                                                             |
| -------------------------------------- | ---------------------------------------------------------------- |
| `corex directive new <名称>`           | 写进指令库（`<数据目录>/corex.db`），默认入口                |
| `corex directive new --file <目录>`    | 只写文件，不入库（脚手架 / 要一份能提交的 JSON）                  |
| `corex directive import <文件\|目录>`  | 把已有 JSON 收进库；目录递归，相对子目录成为分组                  |
| Studio                                | 通过 IPC 的 `save_directive` / `import_directives`，形状见 [IPC 协议](./IPC协议.md) |

进库前会过 `run` 走的那**两道门**（动作是否注册、权限声明够不够），所以库里的指令都是跑得起来的。
想跑一份**不入库**的 JSON（CI、agent 生成的临时文件）用 `corex run <路径>`。

## 顶层结构

```json
{
  "name": "hello",
  "description": "...",
  "version": "1.0",
  "bucket": "data",
  "inputs": [],
  "variables": {},
  "triggers": [],
  "permissions": {},
  "steps": [],
  "on_error": "abort"
}
```

`name` 与 `steps` 必填。`bucket` 可选：`system | network | data | ui | logic | plugin`。`on_error` 默认 `abort`。

`bucket` 只是**给人分组用**的标签（`corex actions` 的动作分类同一套写法，编辑器据此在侧栏归类），
不影响执行；取值必须在这六个之内，写别的会在解析期被拒。

### 输入（Inputs）

```json
{
  "inputs": [
    {
      "name": "who",
      "description": "Who to greet",
      "required": false,
      "default": "world"
    }
  ]
}
```

已声明的默认值会先经 `{{ }}` 解析，再在调用方未提供该键、或提供了 `null` / 空白字符串时，合并进 `ctx.input`。

### 变量（Variables）

顶层 `variables` 在启动时**多轮**解析后写入 `ctx.variables`，因此同一 map 内可以互相引用（例如 `"dist": "{{base}}/out"`），**不依赖书写顺序**。循环依赖会报错。在步骤上使用 `save_to`，可将该步骤的输出写入变量名。

## 步骤（Steps）

`steps` 是一组无标签（untagged）节点：

| 类型     | 必填键                  | 说明                                                                                                  |
| -------- | ----------------------- | ----------------------------------------------------------------------------------------------------- |
| Action   | `id`, `action`          | 可选 `params`、`save_to`、`when`、`on_error`、`retry`、`expect`                                         |
| If       | `id`, `if`, `then`      | 可选 `else`                                                                                           |
| Repeat   | `id`, `repeat`, `steps` | `repeat.count` **或** `repeat.each`；可选 `max_concurrency`（与 `repeat` 同级，见 [Repeat](#repeat)） |
| Parallel | `id`, `parallel`        | 可选 `max_concurrency`（写死的分支列表）                                                              |
| Steps    | `steps`                 | 顺序块：把多步收成一个步骤（好放进 `parallel` 的分支）；可选 `id`                                  |

### Action 步骤

```json
{
  "id": "greet",
  "action": "template.render",
  "params": { "template": "Hello, {{input.who}}!" },
  "save_to": "message",
  "when": "{{variables.enabled}}",
  "on_error": "continue",
  "retry": 2
}
```

- **`action`**：Action ID（见 [actions.md](内置Action.md)）。
- **`save_to`**：将步骤结果存入 `variables[<name>]`（亦可直接用 `{{name}}` 引用）。
- 步骤输出始终记录在 `step.<id>` 下，供后续引用。
- **`on_error`**：覆盖顶层策略。`continue` 失败时写入 `Null` 到 `step.<id>` 并继续；`skip` 不写入 `step_outputs`；`abort`（默认）中止流水线。
- **权限拒绝例外**：无论 `on_error` 为何值，`PermissionDenied` **始终中止**该步骤（及整条流水线），避免用 `continue` 绕过门禁。
- **`retry`**：默认关闭。可写整数（失败后再试 N 次），或对象 `{ "max_attempts", "backoff_ms", "on_error_codes" }`。`PermissionDenied` 永不重试；`ui.key` / `ui.type` / `http.send` / `shell.run` / `exec.run` / `notify.send` 这类有外部副作用的动作不自动重试。
- **`expect`**：动作成功后在超时窗口内轮询条件。超时返回 `ui_sync_timeout`。

```json
{
  "id": "click_save",
  "action": "ui.element.click",
  "params": { "name": "保存", "safe": true },
  "retry": {
    "max_attempts": 3,
    "backoff_ms": 200,
    "on_error_codes": ["ui_sync_timeout", "ui_not_clickable", "ui_stale_ref"]
  },
  "expect": {
    "timeout_ms": 4000,
    "poll_interval_ms": 200,
    "element": { "name": "已保存", "state": "present" }
  }
}
```

`expect` 可含 `element`（`present` / `absent` / `enabled`）、`window`、`match` / `stable` / `changed`（分别复用 `capture.wait_match` / `wait_stable` / `wait_change`）。超时按 `[runtime].ui_profile` 缩放。

### If

```json
{
  "id": "branch",
  "if": { "eq": ["{{input.mode}}", "prod"] },
  "then": [
    { "id": "a", "action": "template.render", "params": { "template": "prod" } }
  ],
  "else": [
    { "id": "b", "action": "template.render", "params": { "template": "dev" } }
  ]
}
```

### Repeat

```json
{
  "id": "loop",
  "repeat": { "count": 3, "as": "item", "index": "index" },
  "steps": [
    {
      "id": "tick",
      "action": "template.render",
      "params": { "template": "n={{item}}" }
    }
  ]
}
```

或遍历列表：

```json
{
  "repeat": { "each": "{{items}}", "as": "item", "index": "i" }
}
```

`repeat` 有两种跑法，由与它**同级**的 `max_concurrency` 决定 —— 一眼看得出这一步是不是
并发的；两种跑法**语义不同**，不是纯性能开关：

| 跑法         | 写法                             | 语义                                                                       | 适合                                    |
| ------------ | -------------------------------- | -------------------------------------------------------------------------- | --------------------------------------- |
| 串行（默认） | 省略 `max_concurrency`，或写 `1` | 元素共享**一份**上下文：前一个元素写下的变量，后一个元素看得见             | 元素之间有依赖（累加、按序推进）        |
| 并发         | `"max_concurrency": N`（`N > 1`）  | 每个元素拿一份**上下文副本**出发，跑完按元素顺序合并回来：元素之间互不可见 | 元素互不依赖的 IO（分片上传、批量请求） |

```json
[
  {
    "id": "loop",
    "repeat": { "each": "{{plan.chunks}}", "as": "part" },
    "steps": []
  },
  {
    "id": "loop",
    "max_concurrency": 4,
    "repeat": { "each": "{{plan.chunks}}", "as": "part" },
    "steps": []
  }
]
```

`count` 与 `each` 都能并发（`count` 下 `as` / `index` 绑的都是序号）。并发时在途资源
≈ `max_concurrency × 单元素占用`，按内存 / 带宽 / 服务端限流调。

### Parallel

`parallel` 是**写死的**一组分支，每支并发跑；`max_concurrency` 与它同级：

```json
{
  "id": "fanout",
  "max_concurrency": 4,
  "parallel": [
    { "id": "a", "action": "template.render", "params": { "template": "A" } },
    { "id": "b", "action": "template.render", "params": { "template": "B" } }
  ]
}
```

并发度 = 若设置了 `max_concurrency` 则用其值，否则用配置中的 `runtime.max_parallel`（默认 8）。当有效最大值 **≤ 1**（或仅有一个分支）时，步骤 **顺序** 执行。当 **max > 1** 且有多个分支时，引擎 **并发** 执行（`buffer_unordered`）。

分支各拿一份**上下文副本**出发，跑完按序号合并回来：分支之间看不到彼此的改动
（`save_to` 最终值来自最后一个分支）。要并发跑一个**集合**（分片上传、批量请求），
用 [`repeat` + `max_concurrency`](#repeat)。

并行分支若有多个错误，引擎 **优先保留权限拒绝**（`is_permission_denied`），再回退到先遇到的其它失败。

### Steps（顺序块）

一个分支只能放**一个**步骤，而真实流程常常需要「先算再提交」这种两步串起来的分支。
用 `steps` 把几步收成一个步骤即可：

```json
{
  "id": "fanout",
  "max_concurrency": 2,
  "parallel": [
    {
      "id": "digest_and_bind",
      "steps": [
        {
          "id": "digest",
          "action": "generate.hash",
          "params": { "path": "{{input.file}}" }
        },
        {
          "id": "patch",
          "action": "http.send",
          "params": {
            "url": "{{input.base}}/api/v1/upload/hash",
            "method": "PATCH",
            "json": {
              "id": "{{steps.session.data.id}}",
              "hash": "{{steps.digest.hex}}"
            }
          }
        }
      ]
    },
    {
      "id": "parts",
      "repeat": { "each": "{{steps.plan.chunks}}", "as": "part" },
      "steps": [
        {
          "id": "put",
          "action": "http.send",
          "params": { "url": "{{input.base}}/api/v1/upload/chunk" }
        }
      ]
    }
  ]
}
```

顺序块的值是它最后一步的值；里面的 `save_to` / `step.<id>` 与普通步骤一样。

## 条件（`when` / `if`）

无标签形式：

| 形式                      | 示例                              |
| ------------------------- | --------------------------------- |
| 表达式字符串              | `"{{variables.enabled}}"`（真值） |
| `eq` / `ne` / `gt` / `lt` | `{ "eq": ["a", "b"] }`            |
| `contains`                | `{ "contains": ["haystack", "needle"] }` |
| `and` / `or` / `not`      | 嵌套列表 / box                    |

操作数经同一套 `{{ }}` 解析器解析。`contains` 在数组里找元素、在字符串里找子串、在 map 里找键；
元素比较是宽松的（`0` 与 `"0"` 相等）；数组里是对象时 `needle` 按**子集**匹配
（某一项含有 `needle` 的全部键值就算命中），所以不必把服务端对象的字段抄全。

## 占位符解析器

模式（花括号内允许空白）：

| 表达式                                | 解析为                              |
| ------------------------------------- | ----------------------------------- |
| `{{input.x}}`                         | 指令输入 `x`（其后可跟可选路径）    |
| `{{input}}`                           | 整个输入 map                        |
| `{{env.HOME}}`                        | 环境变量                            |
| `{{step.id}}` / `{{steps.id.path}}`   | 先前步骤的输出                      |
| `{{variables.name}}` / `{{var.name}}` | 变量                                |
| `{{name}}`                            | 裸名：先变量，再输入                |
| `{{directive_input}}`                 | 可选的整份文档 Directive 输入 Value |

若字符串 **恰好** 是一个 `{{expr}}`，则保留 Value 类型；混合字符串会插值为字符串。

它只做 **取值**：花括号内是变量名（可跟点分路径），**不认过滤器、函数调用和 `{% %}`**——
写 `{{a | b}}` 只会得到「变量未定义: a | b」。要做拼接以外的加工（编码、格式化、条件、
循环），用 [`template.render`](内置Action.md#templaterender)：它的参数**不经本解析器**，
原样交给 MiniJinja，只是名字规则与上表一致。

步骤级的 `when`、`if` 条件仍然是本解析器的表达式，不套 MiniJinja。

## 权限（Permissions）

```json
{
  "permissions": {
    "network": true,
    "filesystem": true,
    "shell": true,
    "clipboard": true,
    "notifications": true,
    "ui": true,
    "capture": true,
    "secret": true
  }
}
```

| 规则                     | 行为                                                                              |
| ------------------------ | --------------------------------------------------------------------------------- |
| **全部标志省略 / false** | **全部允许**（无限制）— 像 `hello.json` 这类简单指令无需声明                      |
| **任一标志为 `true`**    | 仅允许已声明的类别；其余 → permission denied（`on_error: continue` **不能**吞掉） |

类别映射（摘要）：`shell.run` / `exec.run` / bootstrap → shell；`http.send` → network；`clipboard.get` → clipboard（`clipboard.set` 为 clipboard **+ filesystem**，因为它的 `image` 模式会读磁盘）；`notify.send` → notifications；`ui.*` → ui；`capture.screenshot` / `capture.monitors` / `capture.wait_*` → capture（`capture.ocr` / `capture.find` / `capture.crop` 只读图片文件，归 filesystem；`capture.wait_match` 还要 filesystem 读模板）；`keyring.*` → secret；file/copy/scrub/shade/compression/morph/generate.path/codec（除 `codec.json.parse` 外）/capture.crop/capture.ocr/capture.find → filesystem。

在配置中设置 `[runtime].strict_permissions = true`，可 **拒绝** 省略全部权限标志的指令（企业模式）。

## 示例配方（Recipes）

| 目标                | 示例指令                                                                                                                                                 |
| ------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 索引 / 目录         | [`examples/directives/README.md`](../../examples/directives/README.md)                                                                                   |
| Hello / 输入        | [`hello.json`](../../examples/directives/hello.json)                                                                                                     |
| 占位符解析器        | [`resolver-demo.json`](../../examples/directives/resolver-demo.json)                                                                                     |
| 控制流              | [`control-flow.json`](../../examples/directives/control-flow.json), [`control-flow-advanced.json`](../../examples/directives/control-flow-advanced.json) |
| HTTP GET → 文件     | [`http-save-body.json`](../../examples/directives/http-save-body.json)                                                                                   |
| HTTP POST JSON      | [`http-post-json.json`](../../examples/directives/http-post-json.json)                                                                                   |
| HTTP → JSON → patch | [`http-extract-patch.json`](../../examples/directives/http-extract-patch.json)                                                                           |
| Codec 流水线        | [`codec-pipeline.json`](../../examples/directives/codec-pipeline.json)                                                                                   |
| file.write 模式     | [`file-write-modes.json`](../../examples/directives/file-write-modes.json)                                                                               |
| 时间戳 → JSON/JS    | [`inject-build-time.json`](../../examples/directives/inject-build-time.json)                                                                             |
| Bing 建议 + 解析    | [`bing-suggest.json`](../../examples/directives/bing-suggest.json)                                                                                       |
| 剪贴板 + 通知       | [`clipboard-notify.json`](../../examples/directives/clipboard-notify.json)                                                                               |
| shell.run 宿主      | [`shell-host-demo.json`](../../examples/directives/shell-host-demo.json)                                                                                 |
| UI 自动化           | [`wechat-send-message.json`](../../examples/directives/wechat-send-message.json)                                                                         |

典型链路：`http.send` → `codec.json.parse` → 在 `file.write` 中使用 `{{parsed.field}}`（无需单独的 query action）。

## Triggers

```json
{
  "triggers": [
    {
      "type": "cron",
      "expr": "0 9 * * 1-5",
      "timezone": "local"
    },
    {
      "type": "watch",
      "paths": ["./src"],
      "includes": [],
      "excludes": ["**/node_modules/**"],
      "debounce_ms": 300,
      "debounce": "trailing",
      "throttle_ms": 1200,
      "throttle": "both",
      "immediate": false,
      "poll": false,
      "events": []
    }
  ]
}
```

| cron 字段  | 默认                                    | 说明                       |
| ---------- | --------------------------------------- | -------------------------- |
| `expr`     | （必填）                                | 5 或 6 字段 cron 表达式    |
| `timezone` | `runtime.cron_timezone`（默认 `local`） | `local` / `utc` / `±HH:MM` |

| watch 字段              | 默认                                               | 说明                                                                                                                                     |
| ----------------------- | -------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `paths`                 | （必填）                                           | 监听根路径（文件或目录）                                                                                                                 |
| `includes` / `excludes` | `[]` / 内置 `.git`、`node_modules`、`test-results` | glob 过滤（与 copy.run 语义一致）                                                                                                        |
| `debounce_ms`           | `300`                                              | **防抖窗口**：从最后一个 FS 事件起算的安静期，结束才放行。FS 层只做同一文件连续事件的合并（去重 / 重命名，≤ 25ms），不计时               |
| `debounce`              | `trailing`                                         | **防抖边沿**：`trailing` 安静期结束跑一次 / `leading` 仅首次事件立即跑 / `both` 首次立即跑 + 安静期结束补跑                              |
| `throttle_ms`           | `max(debounce×2, 1000)`                            | **节流窗口**：两次执行之间的最小间隔（必须 `> 0`）；连续触发时每 `throttle_ms` 至少跑一次。旧字段 `cooldown_ms` 会解析失败，请改用本字段 |
| `throttle`              | `both`                                             | **节流边沿**：`both` 首次立即跑 + 窗口结束补跑一次 / `leading` 仅首次立即跑 / `trailing` 仅窗口结束跑一次                                |
| `immediate`             | `false`                                            | supervisor 启动后立刻执行一次，并刷新两级门的窗口；`immediate` 时 register 后至 `run_now` 完成前忽略 FS 事件，避免启动双跑               |
| `poll`                  | `false`                                            | 使用 PollWatcher 代替 OS 原生 watcher                                                                                                    |
| `events`                | `[]`（全部内容变更 kind）                          | 可选白名单：`create`、`modify`、`remove`、`access`                                                                                       |

流水线：`FS 事件 → 合并 → 防抖门(debounce_ms) → 节流门(throttle_ms) → run_directive`。详见 [架构 · Watch 事件管道](./架构.md#watch-事件管道)。

### 防抖与节流

两者是**同一台状态机**，差别只有 lodash 的 `maxWait`：

```js
_.throttle(fn, w, o) === _.debounce(fn, w, { ...o, maxWait: w })
```

| 级   | 字段                       | 额外保证                                                           |
| ---- | -------------------------- | ------------------------------------------------------------------ |
| 防抖 | `debounce_ms` + `debounce` | 没有 `maxWait`：一阵抖动**只跑一次**（安静期之后）                 |
| 节流 | `throttle_ms` + `throttle` | `maxWait = throttle_ms`：连续触发时**每 `throttle_ms` 至少跑一次** |

`leading` / `trailing`（两个键取值相同）只决定「哪条边沿执行」：

| 取值       | 等价 lodash 选项                 | 首次触发 | 窗口内再有触发             |
| ---------- | -------------------------------- | -------- | -------------------------- |
| `leading`  | `leading: true, trailing: false` | 立即执行 | 不产生后续执行 ⚠️          |
| `trailing` | `leading: false, trailing: true` | 不执行   | 合并，窗口结束时执行一次   |
| `both`     | 两者皆是（lodash 默认）          | 立即执行 | 合并，窗口结束时再执行一次 |

- 「窗口」在防抖里是**安静期**（从最后一个触发起算，每次触发往后推）；在节流里是**两次执行之间的最小间隔**（由 `maxWait` 保证，不会被后续触发顺延）。
- 只有 `leading` 会**落后**：窗口内到达的触发不产生后续执行，而它们发生在上一次执行**之后**——那次执行看不到它们，要等下一个窗口外的触发才会重跑。注册时会对 `leading` 打一条 warn。
- 想「首个事件立刻跑」用 `debounce: leading`（最快，代价是抖动期间的改动被吞）；想「不丢改动」就保持默认（`debounce: trailing` + `throttle: both`）。
- **例外：单飞**。一次只跑一轮（CAS + `is_running`）。边沿放行的执行若撞上正在跑的那轮，会等它收尾再执行——只会**推迟**，不会并发，也不会因此变成两轮；`leading` 在窗口内该丢的照丢（包括运行期间到达的改动）。

JSON `triggers` 规则：

- 同一指令 **可同时** 声明 **1 个** `watch` **和** **1 个** `cron`（互不排斥）
- 同一指令 **不可** 声明多个 `watch` 或多个 `cron`
- 运行时：每种类型 **最多一个** 守护进程（`corex watch run` 与 `corex cron run` 可同时对同一指令各启一个）
- `paths` / `expr` 支持 `{{variables.*}}`、`{{env.*}}` 等占位符（supervisor 启动时解析，与 steps 相同）

- **`corex run <name>`** — 手动执行（无需在 triggers 声明）
- **`corex schedule`** — 列出可用指令
- **`corex watch run|ps|attach|logs|send|stop|restart`** — 文件监听守护（**操作用指令名，非 pid**）
- **`corex cron run|ps|attach|logs|send|stop|restart`** — cron 守护（同上）

常用 watch/cron 流程：

```text
corex watch run build-client         # 后台启动
corex watch run build-client --immediate   # 启动后立即跑一次
corex watch run build-client --foreground   # 前台开发（Ctrl+C 停止）
corex watch attach build-client      # 查看日志；Ctrl+C 退出查看，不停止守护
corex watch ps                    # NAME 列为指令名
corex watch send build-client run-now
corex watch stop build-client
corex watch stop build-client --force   # 立即终止进行中的构建
corex watch send build-client run-now
```

## 示例（Examples）

多步流水线：

- [`examples/directives/hello.json`](../../examples/directives/hello.json)
- [`examples/directives/control-flow.json`](../../examples/directives/control-flow.json)
- [`examples/directives/copy-demo.json`](../../examples/directives/copy-demo.json)
- [`examples/directives/triggers-declared.json`](../../examples/directives/triggers-declared.json) — `triggers.cron` / `triggers.watch`
- 索引：[examples/directives/README.md](../../examples/directives/README.md)

单 Action 最小示例：[examples/actions/](../../examples/actions/README.md)

## Related

- [actions.md](内置Action.md)
- [schemas/directive.schema.json](../../schemas/directive.schema.json)
- [ipc-protocol.md](IPC协议.md)
- [architecture.md](架构.md)（含 [Supervisor](架构.md#supervisor-子系统cron--watch)）
- [cron表达式.md](cron表达式.md)（`tokio-cron-scheduler` → croner 3 表达式规则）
