# Directive 示例索引

本目录为 `corex run <name>` 可直接运行的 JSON 指令示例。文件名（不含扩展名）即指令名。

**单 Action 最小示例：** [examples/actions/](../actions/README.md)
**编写与配置说明：** [docs/guide/指令与输入配置.md](../../docs/guide/指令与输入配置.md)
**完整文档入口：** [docs/README.md](../../docs/README.md)

同步到用户数据目录（可选）：

```text
<corex.exe 所在目录>\directives\
```

（exe 目录不可写时回退到 `%LOCALAPPDATA%\corex\directives\`）

验证全部示例能否解析且 action 已注册：

```powershell
cargo test -p corex-engine --test examples
corex validate examples/directives/<file>.json
corex validate examples/actions/<file>.json
```

## 入门

| 文件                                                       | 说明                                                        | 运行示例                              |
| ---------------------------------------------------------- | ----------------------------------------------------------- | ------------------------------------- |
| [hello.json](./hello.json)                                 | 最小指令：`inputs` / `variables` / `save_to` / `file.write` | `corex run hello`                     |
| [resolver-demo.json](./resolver-demo.json)                 | 占位符：`input` / `env` / `variables` / `step.*`            | `corex run resolver-demo`             |
| [control-flow.json](./control-flow.json)                   | `if` / `else` / `repeat.count`                              | `corex run control-flow -i mode=prod` |
| [control-flow-advanced.json](./control-flow-advanced.json) | `repeat.each` / `parallel` / `when` / `on_error`            | `corex run control-flow-advanced`     |

## HTTP 与数据

| 文件                                                 | 说明                                                                 | 运行示例                                                             |
| ---------------------------------------------------- | -------------------------------------------------------------------- | -------------------------------------------------------------------- |
| [http-save-body.json](./http-save-body.json)         | GET + query/headers/token → 写文件                                   | `corex run http-save-body -i url=https://httpbin.org/get -i q=corex` |
| [http-post-json.json](./http-post-json.json)         | POST JSON → 解析 → 模板输出                                          | `corex run http-post-json`                                           |
| [http-extract-patch.json](./http-extract-patch.json) | POST httpbin → JSON 提取 → `file.write` regex                        | `corex run http-extract-patch`                                       |
| [bing-suggest.json](./bing-suggest.json)             | 模板拼 URL + `http.send` + `codec.json.parse`                        | `corex run bing-suggest -i qry=rust`                                 |
| [html-crawl.json](./html-crawl.json)                 | 抓网页：`http.send` + `html.select`/`links`/`text` + `contains` 条件 | `corex run html-crawl -i url=https://example.com`                    |
| [codec-pipeline.json](./codec-pipeline.json)         | Base64 / MD5 / JSON 解析链                                           | `corex run codec-pipeline`                                           |

## 文件与生成

| 文件                                                 | 说明                                                                                                                               | 运行示例                                                  |
| ---------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------- |
| [file-write-modes.json](./file-write-modes.json)     | `overwrite` / `splice` / `str_replace` / `json_set` / `regex` / `lines`                                                            | `corex run file-write-modes`                              |
| [file-ops-demo.json](./file-ops-demo.json)           | `file.copy` + `file.remove`                                                                                                        | `corex run file-ops-demo`                                 |
| [dir-ops-demo.json](./dir-ops-demo.json)             | `dir.write` / `read` / `update` / `remove`                                                                                         | `corex run dir-ops-demo`                                  |
| [copy-demo.json](./copy-demo.json)                   | `copy.run` 目录/文件复制                                                                                                           | `corex run copy-demo`                                     |
| [compression-demo.json](./compression-demo.json)     | `compression.compress` + `decompress`                                                                                              | `corex run compression-demo`                              |
| [generate-path-demo.json](./generate-path-demo.json) | `generate.path` 路径列表                                                                                                           | `corex run generate-path-demo`                            |
| [inject-build-time.json](./inject-build-time.json)   | 时间戳注入 JSON / JS marker                                                                                                        | `corex run inject-build-time -i json_path=./package.json` |
| [generate-demo.json](./generate-demo.json)           | UUID / 时间戳 / CVID                                                                                                               | `corex run generate-demo`                                 |
| [upload-chunked.json](./upload-chunked.json)         | 大文件分片上传：`generate.chunks` 切块 + `generate.hash` 算摘要 → PATCH 绑定（秒传判定）→ `http.send` multipart 逐片（带断点续传） | `corex run upload-chunked -i file=D:/big.bin`             |
| [scrub-demo.json](./scrub-demo.json)                 | `scrub.run` 递归删除匹配文件                                                                                                       | `corex run scrub-demo`                                    |
| [shade-demo.json](./shade-demo.json)                 | `shade.convert` PNG→JPEG                                                                                                           | `corex run shade-demo`                                    |
| [morph-demo.json](./morph-demo.json)                 | `morph.export` / `merge` / `split`（需 `-i pdf_path=`）                                                                            | `corex run morph-demo -i pdf_path=...`                    |

## 系统与桌面

| 文件                                             | 说明                                           | 运行示例                                  |
| ------------------------------------------------ | ---------------------------------------------- | ----------------------------------------- |
| [exec-run-demo.json](./exec-run-demo.json)       | `exec.run` 脚本文件执行                        | `corex run exec-run-demo`                 |
| [shell-host-demo.json](./shell-host-demo.json)   | `shell.run`：`host` / `wait` / `allow_nonzero` | `corex run shell-host-demo`               |
| [shell-input-demo.json](./shell-input-demo.json) | `shell.run`：`input` 自动应答交互式提问        | `corex run shell-input-demo`              |
| [clipboard-notify.json](./clipboard-notify.json) | 剪贴板读写 + 桌面通知                          | `corex run clipboard-notify -i text=你好` |
| [scan-env-demo.json](./scan-env-demo.json)       | `scan.os` 系统信息摘要                         | `corex run scan-env-demo`                 |
| [keyring-demo.json](./keyring-demo.json)         | `keyring.set` + `keyring.get`                  | `corex run keyring-demo`                  |
| [bootstrap-demo.json](./bootstrap-demo.json)     | `bootstrap.inspect`（Windows）                 | `corex run bootstrap-demo`                |

## UI 自动化（Windows）

| 文件                                                   | 说明                                       | 运行示例                                                                |
| ------------------------------------------------------ | ------------------------------------------ | ----------------------------------------------------------------------- |
| [ui-smoke-notepad.json](./ui-smoke-notepad.json)       | 13 个 `ui.*` 动作冒烟（Win11 记事本）      | `corex run ui-smoke-notepad`                                            |
| [wechat-send-message.json](./wechat-send-message.json) | 微信发消息（实验性，需授权）               | `corex run wechat-send-message -i contact=文件传输助手 -i message=你好` |
| [capture-demo.json](./capture-demo.json)               | `capture.screenshot` / `crop` / `monitors` | `corex run capture-demo`                                                |

## 声明式与动态触发器

| 文件                                                 | 说明                                                                                                                  |
| ---------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| [triggers-declared.json](./triggers-declared.json)   | `triggers.cron` / `triggers.watch` 声明（含 `debounce` / `throttle` 边沿）；配合 `corex cron run` / `corex watch run` |
| [cron-schedule-demo.json](./cron-schedule-demo.json) | `cron.schedule` 动态注册（需 `corex cron run`）                                                                       |

手动执行始终用 `corex run <name>`，无需在 JSON 中声明。

## 常见占位符

| 写法                        | 含义                                         |
| --------------------------- | -------------------------------------------- |
| `{{input.name}}`            | 指令输入                                     |
| `{{env.TEMP}}`              | 环境变量                                     |
| `{{variables.x}}` / `{{x}}` | 顶层 `variables` 或 `save_to`                |
| `{{step.fetch.status}}`     | 某步输出字段                                 |
| `{{message}}`               | 等价于 `variables.message`（`save_to` 写入） |

## 权限

未声明 `permissions` 时默认 **allow-all**。一旦声明任一 `permissions.*: true`，则仅允许对应类别，其余 action 会被拒绝。企业环境可设 `[runtime].strict_permissions = true` 拒绝未声明权限的指令。

详见 [指令 JSON](../../docs/reference/指令JSON.md) 与 [指令与输入配置](../../docs/guide/指令与输入配置.md#8-权限)。
