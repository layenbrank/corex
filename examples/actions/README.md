# 单 Action 最小示例

每个文件为**单步** Directive，演示一个 Action ID 的常用参数。多步流水线见 [`../directives/`](../directives/)。

运行方式：

```powershell
corex run examples/actions/file.copy.json
corex validate examples/actions/file.copy.json
```

验证全部示例（含本目录与 directives）：

```powershell
cargo test -p corex-engine --test examples
```

## 索引

| Action ID | 示例文件 | 多步参考 |
|-----------|----------|----------|
| `shell.run` | [shell.run.json](./shell.run.json) | [shell-host-demo.json](../directives/shell-host-demo.json) |
| `exec.run` | [exec.run.json](./exec.run.json) | [exec-run-demo.json](../directives/exec-run-demo.json) |
| `http.send` | [http.send.json](./http.send.json) | [http-post-json.json](../directives/http-post-json.json) |
| `clipboard.get` / `set` | [clipboard.set.json](./clipboard.set.json) | [clipboard-notify.json](../directives/clipboard-notify.json) |
| `notify.send` | [notify.send.json](./notify.send.json) | [clipboard-notify.json](../directives/clipboard-notify.json) |
| `file.read` / `write` / `update` | [file.write.json](./file.write.json) · [file.update.json](./file.update.json) | [file-write-modes.json](../directives/file-write-modes.json) |
| `file.copy` / `remove` | [file.copy.json](./file.copy.json) · [file.remove.json](./file.remove.json) | [file-ops-demo.json](../directives/file-ops-demo.json) |
| `dir.write` / `read` / `update` / `remove` | [dir.write.json](./dir.write.json) · [dir.read.json](./dir.read.json) | [dir-ops-demo.json](../directives/dir-ops-demo.json) |
| `template.render` | [template.render.json](./template.render.json) | [hello.json](../directives/hello.json) |
| `cron.schedule` | [cron.schedule.json](./cron.schedule.json) | [cron-schedule-demo.json](../directives/cron-schedule-demo.json) |
| `keyring.*` | [keyring.set.json](./keyring.set.json) | [keyring-demo.json](../directives/keyring-demo.json) |
| `copy.run` | [copy.run.json](./copy.run.json) | [copy-demo.json](../directives/copy-demo.json) |
| `scrub.run` | [scrub.run.json](./scrub.run.json) | [scrub-demo.json](../directives/scrub-demo.json) |
| `shade.convert` | [shade.convert.json](./shade.convert.json) | [shade-demo.json](../directives/shade-demo.json) |
| `compression.*` | [compression.compress.json](./compression.compress.json) | [compression-demo.json](../directives/compression-demo.json) |
| `generate.*` | [generate.uuid.json](./generate.uuid.json) | [generate-demo.json](../directives/generate-demo.json) |
| `generate.path` | [generate.path.json](./generate.path.json) | [generate-path-demo.json](../directives/generate-path-demo.json) |
| `bootstrap.*` | [bootstrap.inspect.json](./bootstrap.inspect.json) | [bootstrap-demo.json](../directives/bootstrap-demo.json) |
| `codec.*` | [codec.base64.encode.json](./codec.base64.encode.json) | [codec-pipeline.json](../directives/codec-pipeline.json) |
| `scan.os` | [scan.os.json](./scan.os.json) | [scan-env-demo.json](../directives/scan-env-demo.json) |
| `capture.*` | [capture.screenshot.json](./capture.screenshot.json) | [capture-demo.json](../directives/capture-demo.json) |
| `ui.*` | [ui.window.list.json](./ui.window.list.json) | [ui-smoke-notepad.json](../directives/ui-smoke-notepad.json) |
| `dialog.*` / `url.open` / `process.*` | [dialog.confirm.json](./dialog.confirm.json) · [url.open.json](./url.open.json) · [process.list.json](./process.list.json) | — |
| `morph.*` | [morph.export.json](./morph.export.json) | [morph-demo.json](../directives/morph-demo.json) |

平台标记：`capture.*`、`bootstrap.*`、`ui.*` 主要为 **Windows**；`morph.meta` / `render` 等渲染类需要捆绑的 `pdfium.dll`。
