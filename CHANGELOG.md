# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

See also [Conventional Commits](https://www.conventionalcommits.org/).

---
## [15.0.0](https://github.com/layenbrank/corex/compare/v14.0.0..v15.0.0) - 2026-12-31

### 💥 Breaking Changes

- **(release)** 平台标识改用 Rust target triple
> BREAKING CHANGE:release 资产名 corex-{tag}-windows-x64.zip 改为 corex-{tag}-x86_64-pc-windows-msvc.zip · ([`35ceec4`](https://github.com/layenbrank/corex/commit/35ceec4aa904705a37bc7b77cbe2378efaa7fbf9)) · lh

- 指令收敛到 SQLite 与 JSON，新增 UI 稳定层和 MCP 内联图像
> BREAKING CHANGE:移除 YAML 指令文件与 [directives].auto_import，详见 docs/changelog/破坏性变更-v15.md · ([`7ea5948`](https://github.com/layenbrank/corex/commit/7ea5948962f911d8cdf81d35f2b3170f152b1c74)) · layen


### 🚀 Features
- **(morph)** 落地 pdfium 渲染与页整理动作 · ([`9a1591e`](https://github.com/layenbrank/corex/commit/9a1591ec30264f5b902a8c80c49b6037c14e37ca)) · lh
- 💥 **(release)** 平台标识改用 Rust target triple — **breaking** · ([`35ceec4`](https://github.com/layenbrank/corex/commit/35ceec4aa904705a37bc7b77cbe2378efaa7fbf9)) · lh
- 💥 指令收敛到 SQLite 与 JSON，新增 UI 稳定层和 MCP 内联图像 — **breaking** · ([`7ea5948`](https://github.com/layenbrank/corex/commit/7ea5948962f911d8cdf81d35f2b3170f152b1c74)) · layen


### 🐛 Bug Fixes
- **(cli)** 退出或 Ctrl+C 时还原 Windows 控制台状态 · ([`c6dc946`](https://github.com/layenbrank/corex/commit/c6dc946169a71a3a84e6adfaeaf34f228c414e5c)) · layen
- **(updater)** 保留改名前的归档名回退，保住 corex update --version <旧版本> · ([`56da52c`](https://github.com/layenbrank/corex/commit/56da52cc82d253b08d14e91ba3dc5f56495dd3c8)) · lh


### 📚 Documentation
- **(morph)** 同步内置 Action 与示例说明 · ([`54e3dd9`](https://github.com/layenbrank/corex/commit/54e3dd971906d525594bbd90f4808e5a69293fee)) · lh


### 🔧 Miscellaneous
- **(mcp)** 添加 Cursor mcp.json 并启用 [mcp] 默认配置 · ([`5cfe3c6`](https://github.com/layenbrank/corex/commit/5cfe3c64f885a2bef4932f390549337c8f477e39)) · layen

---
## [14.0.0](https://github.com/layenbrank/corex/compare/v13.2.0..v14.0.0) - 2026-10-11

### 🚀 Features
- **(mcp)** 收敛为元工具并打完整发版包 · ([`defa6b3`](https://github.com/layenbrank/corex/commit/defa6b36eb747a0c81e997a03dea142b1cbef463)) · layen

---
## [13.2.0](https://github.com/layenbrank/corex/compare/v13.1.0..v13.2.0) - 2026-10-05

### 🚀 Features
- **(daemon,ipc)** cron/watch 作业生命周期走 IPC · ([`4da3c67`](https://github.com/layenbrank/corex/commit/4da3c671f3ebf8792dd7e01f371e811b758e45ac)) · layen


### 📦 Release
- **(release)** bump version to 13.2.0 · ([`321dbb3`](https://github.com/layenbrank/corex/commit/321dbb35788f4c989dd8e1ac0dcf45a59015c62b)) · layen

---
## [13.1.0](https://github.com/layenbrank/corex/compare/v13.0.0..v13.1.0) - 2026-10-05

### 🚀 Features
- **(cli,daemon,mcp)** 对齐 corex.db 与 visible 对外面 · ([`585a784`](https://github.com/layenbrank/corex/commit/585a784b1c674c351faed7fc3c0910be3efd47d0)) · layen
- **(engine)** 预配置系统指令（capture-screenshot） · ([`e2ade62`](https://github.com/layenbrank/corex/commit/e2ade6247feaef4d69cd8859d9b8cb49ce25b110)) · layen
- **(store)** corex.db + visible + camelCase 列 · ([`efc24ca`](https://github.com/layenbrank/corex/commit/efc24ca5516c0e0434f274a1f7c7a10ab4e8f93b)) · layen


### 🐛 Bug Fixes
- **(deps)** wasmtime 抬到 48.0.3，修掉新公告导致的 cargo deny 红灯 · ([`dca5a79`](https://github.com/layenbrank/corex/commit/dca5a797036480e4f10880a632317160530a2ea4)) · lh


### 📚 Documentation
- **(ops)** 发布流程补 --tag 与 git-cliff 写文件的两个坑 · ([`e30b538`](https://github.com/layenbrank/corex/commit/e30b5389ede54af005ccf529d849bee9a38c7c5d)) · lh
- 同步 corex.db 与指令库列名说明 · ([`29ebf2a`](https://github.com/layenbrank/corex/commit/29ebf2a6de86bd44444b3d17eb29bca91eff34fd)) · layen


### 📦 Release
- **(release)** bump version to 13.1.0 · ([`3beef18`](https://github.com/layenbrank/corex/commit/3beef1888d01f90d24516a9974e196f7296ed149)) · layen

---
## [13.0.0](https://github.com/layenbrank/corex/compare/v12.1.0..v13.0.0) - 2026-09-30

### 💥 Breaking Changes

- **(store)** 指令改用 SQLite 唯一真相源，YAML 降级为导入导出
> BREAKING CHANGE:指令与执行日志从「directives/ 目录 + history.jsonl」搬进
> <数据目录>/corex.db（SQLite 唯一真相源）。IPC 去掉 dir 参数、read_directive 的
> text 改名 yaml、新增 delete_directive / import_directives；corex paths --json 的
> directives_dir 换成 database。旧的 directives/ 与 history.jsonl 只在首次打开库时
> 导入一次，原文件保留。详见 docs/changelog/破坏性变更-v13.md。 · ([`497e383`](https://github.com/layenbrank/corex/commit/497e383418e365544d38aaca905d55081db95f06)) · lh


### 🚀 Features
- **(cli,mcp)** CLI 与 MCP 改用指令库，新增 corex directive 命令族 · ([`92a654b`](https://github.com/layenbrank/corex/commit/92a654b4d4dce5f6324a3f050d099f28b0c70e5b)) · lh
- 💥 **(store)** 指令改用 SQLite 唯一真相源，YAML 降级为导入导出 — **breaking** · ([`497e383`](https://github.com/layenbrank/corex/commit/497e383418e365544d38aaca905d55081db95f06)) · lh


### 📚 Documentation
- **(v13)** 指令库迁移说明与全仓文档同步 · ([`885d575`](https://github.com/layenbrank/corex/commit/885d5758be86fba326738a8df0de80c01b5fe002)) · lh


### ♻️ Refactoring
- **(daemon)** 指令层改用指令库，删掉整套文件路径逻辑 · ([`7e2e49b`](https://github.com/layenbrank/corex/commit/7e2e49bfc9c709ffeb0b789cc398cee5994a0559)) · lh


### 🎨 Style
- **(registry)** launch 测试换掉会被 typos 判错的非法枚举值 · ([`428a84a`](https://github.com/layenbrank/corex/commit/428a84aac68d98c13e10b26ab02805c9092a3ddc)) · layen
- **(registry)** 过滤串按对切分改用 as_chunks，跟上 1.98 的 clippy · ([`a5a5680`](https://github.com/layenbrank/corex/commit/a5a568050a2ece537788ea14ee7f2cafb529dd3d)) · layen


### 📦 Release
- **(release)** bump version to 13.0.0 · ([`ac8e669`](https://github.com/layenbrank/corex/commit/ac8e66960b57837f2674d20d8868113b84486fff)) · lh

---
## [12.1.0](https://github.com/layenbrank/corex/compare/v12.0.0..v12.1.0) - 2026-09-23

### 🚀 Features
- **(registry)** 补 text.* 六个字符串动作与 sys.sleep · ([`66dfcad`](https://github.com/layenbrank/corex/commit/66dfcad312decc88de4d70d3204a36734b4408d1)) · layen
- **(registry)** 补 math.* 与 time.* 共九个动作 · ([`521244f`](https://github.com/layenbrank/corex/commit/521244f11e5d323b7639f98395556bd9a4815e51)) · layen
- **(registry)** 重做 dialog 系列并补 app.launch / sys.lock · ([`4443371`](https://github.com/layenbrank/corex/commit/4443371d2f94ce952e7647f38b52a106593f7917)) · layen


### 🎨 Style
- 修掉 clippy 与 rustfmt 告警，Quality 门禁恢复干净 · ([`b9ed597`](https://github.com/layenbrank/corex/commit/b9ed597b60d5991b646255cc04ebaa9c84033ce6)) · layen


### 📦 Release
- **(release)** 补齐 12.0.0 版本标注（IPC 示例与 JS 客户端） · ([`7e2baa1`](https://github.com/layenbrank/corex/commit/7e2baa12603737864a27311b499357bab45c879f)) · layen
- **(release)** bump version to 12.1.0 · ([`685994a`](https://github.com/layenbrank/corex/commit/685994ab3b88b45511e80c3cb0cb341a4642c80e)) · layen


---
## [12.0.0](https://github.com/layenbrank/corex/compare/v11.0.0..v12.0.0) - 2026-09-23

### 💥 Breaking Changes

- **(engine)** 指令模型补 bucket 与规范化序列化，校验收进引擎 · ([`7fe05e4`](https://github.com/layenbrank/corex/commit/7fe05e4e989f99f323b346738597430c9dd1e634)) · layen

- **(core,ipc)** 动作输出走帧，排队期间发心跳 · ([`21c0bcb`](https://github.com/layenbrank/corex/commit/21c0bcb39464f15adb880b9829d39a02fcfc7e22)) · layen

- **(registry)** 子进程输出改走上报口，template.render 拿原始参数 · ([`6f92405`](https://github.com/layenbrank/corex/commit/6f9240559be7773e597c33ee89c4fb9c259c6a16)) · layen

- **(daemon)** 指令读写闭环、运行历史与并行调度 · ([`fac9eda`](https://github.com/layenbrank/corex/commit/fac9eda91360f2da0ca86449a715be9088ee52d8)) · layen

- **(cli)** corex paths 子命令，校验与历史改由引擎提供 · ([`017af09`](https://github.com/layenbrank/corex/commit/017af09b65aa2bf3f5618ee3476c243616082285)) · layen


### 🚀 Features
- 💥 **(cli)** corex paths 子命令，校验与历史改由引擎提供 — **breaking** · ([`017af09`](https://github.com/layenbrank/corex/commit/017af09b65aa2bf3f5618ee3476c243616082285)) · layen
- 💥 **(core,ipc)** 动作输出走帧，排队期间发心跳 — **breaking** · ([`21c0bcb`](https://github.com/layenbrank/corex/commit/21c0bcb39464f15adb880b9829d39a02fcfc7e22)) · layen
- 💥 **(daemon)** 指令读写闭环、运行历史与并行调度 — **breaking** · ([`fac9eda`](https://github.com/layenbrank/corex/commit/fac9eda91360f2da0ca86449a715be9088ee52d8)) · layen
- 💥 **(engine)** 指令模型补 bucket 与规范化序列化，校验收进引擎 — **breaking** · ([`7fe05e4`](https://github.com/layenbrank/corex/commit/7fe05e4e989f99f323b346738597430c9dd1e634)) · layen
- **(engine)** 空指令目录首次使用时落几条起步指令 · ([`bda9423`](https://github.com/layenbrank/corex/commit/bda9423f71f22fe0fb65c5316ef2fc0d837c393f)) · layen
- 💥 **(registry)** 子进程输出改走上报口，template.render 拿原始参数 — **breaking** · ([`6f92405`](https://github.com/layenbrank/corex/commit/6f9240559be7773e597c33ee89c4fb9c259c6a16)) · layen


### 📚 Documentation
- v12 破坏性变更说明，接入与参考文档同步 · ([`7280d03`](https://github.com/layenbrank/corex/commit/7280d03bc429007ed09bbd19c9a1f46848151fde)) · layen
- 版本标注同步到 v12.0.0，索引补上 v12 变更说明 · ([`4038d2e`](https://github.com/layenbrank/corex/commit/4038d2ef68963cd66d2aed3fb4045514ca20bc9a)) · layen


### 📦 Release
- **(release)** bump version to 12.0.0 · ([`bcb8334`](https://github.com/layenbrank/corex/commit/bcb833485af4b766fc83eb313a4f4c650c509299)) · layen

---
## [11.0.0](https://github.com/layenbrank/corex/compare/v10.0.0..v11.0.0) - 2026-09-19

### 💥 Breaking Changes

- **(ui)** ui.element.pick 改名 ui.element.inspect
> BREAKING CHANGE:ui.element.pick 不再注册。按 id 匹配的 plugins.disabled /
> disabled_actions 若仍写旧名字，会被当成不存在的动作，禁用不再生效。 · ([`7780a05`](https://github.com/layenbrank/corex/commit/7780a05809d58d20a108afc74444efc8e21aaf5d)) · lh


### 🚀 Features
- **(mcp)** 新增 corex-mcp，把内置 Action 与指令暴露成 MCP 工具 · ([`f3569de`](https://github.com/layenbrank/corex/commit/f3569de549dc9ba26313bbfd221ee897f9c4dc01)) · layen


### 🐛 Bug Fixes
- **(registry)** inspect 的悬停标签真的把字画出来 · ([`2e98920`](https://github.com/layenbrank/corex/commit/2e98920f5e8c310950ed220968f4a709a15413b8)) · lh
- **(registry)** inspect 覆盖层按显示器 DPI 渲染，不再被系统拉伸 · ([`fa55ddb`](https://github.com/layenbrank/corex/commit/fa55ddb7ac9c6cca75f1868c6f2621f413b612b3)) · lh


### 📚 Documentation
- 修复内置 Action 目录表格损坏并统一版本标注到 v10 · ([`325cf36`](https://github.com/layenbrank/corex/commit/325cf360bedf648836168041726d63be4e5abce8)) · layen
- 补全接入、参考与排障文档，修正索引与数据目录表述 · ([`ecefcb5`](https://github.com/layenbrank/corex/commit/ecefcb54c0da6566d997a911e4c42939aa1d1608)) · layen
- 新增破坏性变更-v11 说明并同步版本标注与索引 · ([`a88bd0b`](https://github.com/layenbrank/corex/commit/a88bd0bbb811c1747b97d3151089b671daa5ab99)) · layen


### ♻️ Refactoring
- 💥 **(ui)** ui.element.pick 改名 ui.element.inspect — **breaking** · ([`7780a05`](https://github.com/layenbrank/corex/commit/7780a05809d58d20a108afc74444efc8e21aaf5d)) · lh


### 📦 Release
- **(release)** bump version to 11.0.0 · ([`0200bfb`](https://github.com/layenbrank/corex/commit/0200bfb61401b58b3bc9401d99224e8fd35f5d94)) · layen
- **(release)** 生成 11.0.0 的 CHANGELOG · ([`d20f522`](https://github.com/layenbrank/corex/commit/d20f5224bf5481bf0194a9713dc8caf632b79538)) · layen


### 🔧 Miscellaneous
- **(hooks)** cargo deny 走离线，提交不再被 github 链路左右 · ([`1e3902c`](https://github.com/layenbrank/corex/commit/1e3902c1e7787ada7221b7915ca3d88bd47bd438)) · lh

---
## [10.0.0](https://github.com/layenbrank/corex/compare/v9.0.0..v10.0.0) - 2026-09-18

### 💥 Breaking Changes

- **(daemon)** list_actions 回整份动作目录（带版本号）
> BREAKING CHANGE:`list_actions` 的 `data` 多了一层——`data[].id` 变成 `data.actions[].id`，
> 并新增 `version` / `count` / `bucket` 三个字段。迁移说明与取舍见 `docs/changelog/破坏性变更-v10.md`。 · ([`511cf2a`](https://github.com/layenbrank/corex/commit/511cf2ad2c5cff025c4cd1603809c8c8aa65fb92)) · lh


### 🚀 Features
- **(client)** 目录文档与 token 规则跟上 daemon · ([`528ae46`](https://github.com/layenbrank/corex/commit/528ae4630f63eb2049b1dbf3373bec69e52351ec)) · lh
- 💥 **(daemon)** list_actions 回整份动作目录（带版本号） — **breaking** · ([`511cf2a`](https://github.com/layenbrank/corex/commit/511cf2ad2c5cff025c4cd1603809c8c8aa65fb92)) · lh
- **(ipc)** 连接侧找 token 只有一处规则 · ([`3149d05`](https://github.com/layenbrank/corex/commit/3149d05088912fbc55b16cd78c99244415ff4c25)) · lh


### 🐛 Bug Fixes
- **(client)** 一帧被读块切开时不要损坏多字节字符 · ([`c2a58c8`](https://github.com/layenbrank/corex/commit/c2a58c8bbd28d13f6f87a223c000c21407b0755e)) · lh
- **(daemon,ipc)** 错误码按错误类型给，端点记录在 bind 之后写 · ([`3e8eaa5`](https://github.com/layenbrank/corex/commit/3e8eaa5e9ac30b7112f830a435efd39973085e0f)) · lh
- **(ipc)** 同一条连接上多条请求各自推进 · ([`cf0f655`](https://github.com/layenbrank/corex/commit/cf0f655bcf0d46ef8a7b42dba56213ecf98b0306)) · lh
- **(registry)** 管道回显改成按流增量解码 · ([`538378b`](https://github.com/layenbrank/corex/commit/538378bf94e120e659abcc3851dffc65048c2b77)) · lh


### 🎨 Style
- **(client)** 统一 JS 客户端与测试的代码格式 · ([`0e9bdf5`](https://github.com/layenbrank/corex/commit/0e9bdf5b72652144cbc1bb312136ddfcf4bd2c47)) · lh
- **(examples)** 统一 Electron 示例的代码格式 · ([`a29f91c`](https://github.com/layenbrank/corex/commit/a29f91cb78de9bf738036cbaf8bbeda92ecbbc5c)) · lh


### 📦 Release
- **(release)** bump version to 10.0.0 · ([`ba36623`](https://github.com/layenbrank/corex/commit/ba3662384ca0cd54feb0a7e31bf00d7e5ccdbdb5)) · lh

---
## [9.0.0](https://github.com/layenbrank/corex/compare/v8.1.0..v9.0.0) - 2026-09-17

### 💥 Breaking Changes

- **(ipc)** 端点发现、数据目录覆盖与受控并发执行
> BREAKING CHANGE:每次执行请求占用一个 `max_jobs` 名额，默认 1 即串行；
> `serve_ipc` 的 handler 必须 `Clone + Send + 'static`。 · ([`a16fc1e`](https://github.com/layenbrank/corex/commit/a16fc1e2c7a3b86631cfd0e001f030a269d9c060)) · lh


### 🚀 Features
- **(client)** 零依赖 JS 客户端与 Electron 示例 · ([`67e85dc`](https://github.com/layenbrank/corex/commit/67e85dcf46417ea8d9c6d437f4eb0071ce001235)) · lh
- 💥 **(ipc)** 端点发现、数据目录覆盖与受控并发执行 — **breaking** · ([`a16fc1e`](https://github.com/layenbrank/corex/commit/a16fc1e2c7a3b86631cfd0e001f030a269d9c060)) · lh
- **(registry)** 动作目录，让注册表有机器可读的对外形态 · ([`154aa7d`](https://github.com/layenbrank/corex/commit/154aa7de379556574665b92bc8d5a0810137dcbf)) · lh


### 🐛 Bug Fixes
- **(cliff)** 破坏性变更脚注另起一行，不再黏在描述末尾 · ([`7fb3dfd`](https://github.com/layenbrank/corex/commit/7fb3dfda6ad18ba87544d9a63e06b0f53e30e24b)) · layen
- **(registry)** Windows 管道子进程按 OEM/GBK 解码，修中文乱码 · ([`9bc1cec`](https://github.com/layenbrank/corex/commit/9bc1cec0391249ae70c5121224d798bd1aa57805)) · Cursor Agent
- **(registry)** 修复 Windows CI——bat 引号与 GBK 在 CP1252 上回退 · ([`da4c7f3`](https://github.com/layenbrank/corex/commit/da4c7f3cb3d10f6ac58bffdbfc12bf6205e59ff9)) · Cursor Agent


### 📚 Documentation
- 同步 v9 的协议、接入、配置与破坏性变更 · ([`0b039a1`](https://github.com/layenbrank/corex/commit/0b039a1e920306484e8eedf7f936e1b009691857)) · lh
- 更新内置 Action 和指令 YAML 文档，修正描述与并行处理逻辑 · ([`9a3a92d`](https://github.com/layenbrank/corex/commit/9a3a92d904ff34db935d49ad4e469856e057deb0)) · layen


### 📦 Release
- **(release)** bump version to 9.0.0 · ([`a684b34`](https://github.com/layenbrank/corex/commit/a684b34390cafffd7794826be1377cf7ac897c3a)) · lh
- **(release)** 生成 9.0.0 的 CHANGELOG · ([`af6789b`](https://github.com/layenbrank/corex/commit/af6789b09bd6cdc24618fe00d5d682b7a0092aaa)) · layen


### 🔧 Miscellaneous
- **(typos)** 登记测试里故意拼错的词 · ([`8c49803`](https://github.com/layenbrank/corex/commit/8c498038fccd76a2c7a80cf25b7fab075dbd754d)) · lh

---
## [8.1.0](https://github.com/layenbrank/corex/compare/v8.0.0..v8.1.0) - 2026-09-12

### 🚀 Features
- **(engine)** 步骤顺序块、contains 子集匹配与循环并发度 · ([`73f4a2d`](https://github.com/layenbrank/corex/commit/73f4a2d35a9ded817ae23b9809b31e45d3ffd185)) · layen
- **(registry)** 取文件的一段并摘要——分片上传缺的四块补齐 · ([`c07056f`](https://github.com/layenbrank/corex/commit/c07056f0e972c70e79002dcc3ef1b3bd85d599b9)) · layen
- **(registry)** 打通二进制链路——http.send 出 Bytes，file.write 收回 · ([`bbc884e`](https://github.com/layenbrank/corex/commit/bbc884e6838c5203c3e35d49827ceb61a475ed9c)) · layen
- **(registry)** 新增 html.* / codec.url.* / codec.json.pick，generate 拆开职责 · ([`7acedd9`](https://github.com/layenbrank/corex/commit/7acedd96eb3cfe4127172e201335d2047c54beee)) · layen


### 🐛 Bug Fixes
- **(registry)** 分块拷贝跟着用它的 feature gate · ([`31095b3`](https://github.com/layenbrank/corex/commit/31095b32c05d8370f713e64036b4943825d9debc)) · layen


### 📚 Documentation
- **(examples)** 大文件分片上传指令，对着本机 upload 服务跑通 · ([`fbf69d7`](https://github.com/layenbrank/corex/commit/fbf69d7df4f6b08c50968c0ee8b4df8b3f406675)) · layen
- 补齐二进制链路、新动作与控制流写法 · ([`a37bbe4`](https://github.com/layenbrank/corex/commit/a37bbe43f7d7821bb189045b53c2c136fa9cb268)) · layen


### 📦 Release
- **(release)** bump version to 8.1.0 · ([`cc4c074`](https://github.com/layenbrank/corex/commit/cc4c07453a6587cec2df4add1fef6c86c32be1c1)) · layen

---
## [8.0.0](https://github.com/layenbrank/corex/compare/v7.1.0..v8.0.0) - 2026-09-11

### 💥 Breaking Changes

- **(core,registry)** 动作分组改用 bucket，配置键收敛并拒绝未知键 · ([`4bb87ae`](https://github.com/layenbrank/corex/commit/4bb87aeeaf796d24213f20e26b8874cad203b9ed)) · layen


### 🚀 Features
- **(cli)** 交互体验一轮（history / 符号与颜色 / UTF-8 / 输入校验 / 预览增强） · ([`6453571`](https://github.com/layenbrank/corex/commit/645357170de9ce0aa2a409791e4764c3f0fdab9a)) · layen
- **(cli)** 补全改成回调式，候选由 corex 现算 · ([`f355cec`](https://github.com/layenbrank/corex/commit/f355cecb3119e27dbdef44cfecd95a064a5cc022)) · layen
- **(cli)** doctor 报出控制台编码 · ([`4534a72`](https://github.com/layenbrank/corex/commit/4534a72ab5589b2edcb5ff0140c0a02349a7bd3d)) · layen
- **(core)** 加进度句柄 Reporter，阻塞任务也能上报 · ([`02d183e`](https://github.com/layenbrank/corex/commit/02d183e2a65cf8720fc61be978f39c0ae4aab16c)) · layen
- **(registry)** http.send / morph.* / capture.find 上报分块进度 · ([`6f25668`](https://github.com/layenbrank/corex/commit/6f256689088a5b00825acb3b5eda2d497c55dd5a)) · layen


### 🐛 Bug Fixes
- **(engine)** 并行分支挂上进度上报口 · ([`1279283`](https://github.com/layenbrank/corex/commit/12792835a5115ce12d6529f0d40faa5a16241961)) · layen
- **(registry)** copy.run 按字节上报进度，与 file.copy 共用分块拷贝 · ([`83bcbc1`](https://github.com/layenbrank/corex/commit/83bcbc1fd5ee51a4569a9d6f192b030456bd26cd)) · layen


### 📚 Documentation
- 补全改回调式、进度上报范围与 doctor 编码行 · ([`7c554f9`](https://github.com/layenbrank/corex/commit/7c554f9b19ec86accb039b6d9924a44280850ba3)) · layen


### ♻️ Refactoring
- 💥 **(core,registry)** 动作分组改用 bucket，配置键收敛并拒绝未知键 — **breaking** · ([`4bb87ae`](https://github.com/layenbrank/corex/commit/4bb87aeeaf796d24213f20e26b8874cad203b9ed)) · layen
- **(registry)** 拷贝进度收敛到 util::copy_bytes · ([`82754c7`](https://github.com/layenbrank/corex/commit/82754c7365d4a622fdd47cb283a0276b4f091e01)) · layen


### 🎨 Style
- **(registry)** rustfmt 收一下进度提交里的换行 · ([`c349dfa`](https://github.com/layenbrank/corex/commit/c349dfa1be4ea6537643a94fb606a756b31a95fb)) · layen


### 📦 Release
- **(release)** bump version to 8.0.0 · ([`5a5f693`](https://github.com/layenbrank/corex/commit/5a5f693150d2f9036646d67cdd92335a9475e64d)) · layen

---
## [7.1.0](https://github.com/layenbrank/corex/compare/v7.0.1..v7.1.0) - 2026-09-11

### 🚀 Features
- **(cli)** run 出进度，并补齐诊断与脚手架（doctor / schema / completions / actions <id>） · ([`91566fe`](https://github.com/layenbrank/corex/commit/91566fe4f4fdbc0b97714bf7165c8307c4d21307)) · lh
- **(core,engine)** 执行进度上报口（Observer），长耗时动作可汇报分块进度 · ([`9e3a0e2`](https://github.com/layenbrank/corex/commit/9e3a0e252d7b35dac23faeae9055780c359e008c)) · lh
- **(ipc,daemon)** 请求可开流进度帧，端点解析收敛到 corex-ipc · ([`c7bf378`](https://github.com/layenbrank/corex/commit/c7bf378b12b50c9c032bdabb4dc8dabc94a179bb)) · lh
- **(registry)** file.copy 与删除类动作上报分块进度 · ([`ab17677`](https://github.com/layenbrank/corex/commit/ab17677339b806d3f2fee2bdb2522fb84c5fb32c)) · lh


### 📚 Documentation
- 补 v7 的进度通道、CLI 交互与 IPC 端点说明 · ([`e8044cd`](https://github.com/layenbrank/corex/commit/e8044cd1d5a6e1a2c1e75d75fbde49b0c3b5df9d)) · lh


### 📦 Release
- **(release)** bump version to 7.1.0 · ([`f4a1c8d`](https://github.com/layenbrank/corex/commit/f4a1c8d26fabfc8709296518f0fb559bee6278b0)) · lh

---
## [7.0.1](https://github.com/layenbrank/corex/compare/v7.0.0..v7.0.1) - 2026-09-11

### 📚 Documentation
- **(examples)** 补齐示例索引漏项 · ([`4a2519d`](https://github.com/layenbrank/corex/commit/4a2519db294190eea4f769fc1be3a7326b8edd41)) · lh
- 把 README 与文档索引的版本号同步到 v7.0.0 · ([`0e3e757`](https://github.com/layenbrank/corex/commit/0e3e757fd10a25103ccb534902bf3459f18c4eed)) · lh
- 把文档与技能里的版本代称从 v6 同步到 v7 · ([`576bbe3`](https://github.com/layenbrank/corex/commit/576bbe31bf85733a07cce0a5a34d1b49f59ea0a9)) · lh


### 📦 Release
- **(release)** bump version to 7.0.1 · ([`a973cfb`](https://github.com/layenbrank/corex/commit/a973cfbd9d9c15166fa1cb0d556b37369eb9bbc8)) · lh

---
## [7.0.0](https://github.com/layenbrank/corex/compare/v6.1.0..v7.0.0) - 2026-09-11

### 🚀 Features
- **(engine)** watch 计时收敛为防抖门 + 节流门，并开放执行边沿 · ([`82ca328`](https://github.com/layenbrank/corex/commit/82ca32803483ec263202d1d227ffc07e9f4bd13c)) · lh
- **(registry)** shell.run / exec.run 支持 input 写入子进程 stdin · ([`e44d0f8`](https://github.com/layenbrank/corex/commit/e44d0f8a6c7a47c510cb6065e2268d69d401e77a)) · lh


### 📦 Release
- **(release)** bump version to 7.0.0 · ([`152d5f6`](https://github.com/layenbrank/corex/commit/152d5f6064cc0fc0c8015d3777dcfc91c3a0aa77)) · lh

---
## [6.1.0](https://github.com/layenbrank/corex/compare/v6.0.1..v6.1.0) - 2026-09-10

### 🚀 Features
- **(core)** 抽出 config 模块，配置解析失败即报错 · ([`24087ad`](https://github.com/layenbrank/corex/commit/24087ad92f94126a7df8874eeea8c3216cec1ae5)) · lh
- **(engine)** Directive schema 改由类型生成 · ([`63a51e4`](https://github.com/layenbrank/corex/commit/63a51e45afa3611fabca0844c446f6c6a7acf549)) · lh
- **(updater)** 新增 corex-updater 与 corex update 自更新链路 · ([`1bef5f4`](https://github.com/layenbrank/corex/commit/1bef5f446de9871870c12a4b2c2c3aebc6cbfc86)) · lh


### 🐛 Bug Fixes
- **(engine)** 让 schema 快照测试忽略签出换行风格 · ([`5fd12d9`](https://github.com/layenbrank/corex/commit/5fd12d9ac380ee2ab8d867c5403544284e558cba)) · lh


### 📚 Documentation
- 重组文档导航并补充 v6 变更说明 · ([`c3e1951`](https://github.com/layenbrank/corex/commit/c3e1951f0c14af88b2d2ec42606fff83c42dabac)) · lh


### ♻️ Refactoring
- **(cli)** 拆分 main.rs，把退出码与输出收敛到 exit / output · ([`3d8c60d`](https://github.com/layenbrank/corex/commit/3d8c60db14623f6a2ae67a567539a2d0a16be568)) · lh
- **(core)** 权限声明改由动作提供（PermissionSet） · ([`aa13967`](https://github.com/layenbrank/corex/commit/aa139670e57d285c117621c4c392d58e31e13b63)) · lh
- **(registry)** 拆出 file/ 与 ui/win/ 子模块，归位 ui::kernel · ([`fe6cf49`](https://github.com/layenbrank/corex/commit/fe6cf497e3811131d043cbbfb60bcdcb18788e75)) · lh
- **(registry)** 各内置动作自行声明权限，并修正 capture / clipboard 的声明 · ([`933eaf5`](https://github.com/layenbrank/corex/commit/933eaf51c77afca126df86c51136295a0cc8a85a)) · lh


### 🎨 Style
- 统一命名与文案（去掉 list / apply / load，注释与显示名中文化） · ([`d102344`](https://github.com/layenbrank/corex/commit/d1023442d02ff74279221d712319cf9f7e94fc98)) · lh


### 📦 Release
- **(release)** bump version to 6.1.0 · ([`39c19e7`](https://github.com/layenbrank/corex/commit/39c19e7815d6a65d4a24bb744ea9f227ee2fa8fe)) · lh


### 🔧 Miscellaneous
- **(ci)** 新增质量闸门工作流，发布产物不再包含 pdfium · ([`71713de`](https://github.com/layenbrank/corex/commit/71713de0218034fbdc3d439c0a01e9a4f3f83650)) · lh

---
## [6.0.1](https://github.com/layenbrank/corex/compare/v6.0.0..v6.0.1) - 2026-09-03

### 🐛 Bug Fixes
- **(engine)** 多轮解析 variables 交叉引用，消除偶发未定义 · ([`f92e3c7`](https://github.com/layenbrank/corex/commit/f92e3c7d56d0acd0e81ecd6be1d29382f9e6a40b)) · layen


### 📚 Documentation
- document git-cliff release flow and enrich cliff.toml · ([`a3d922b`](https://github.com/layenbrank/corex/commit/a3d922be6a71b39b3ee7587d30b550acb9a04c14)) · lh


### 📦 Release
- **(release)** bump version to 6.0.1 · ([`57c9e69`](https://github.com/layenbrank/corex/commit/57c9e69616663dedf19c586b310c6c7fe12b6b68)) · layen

---
## [6.0.0](https://github.com/layenbrank/corex/compare/v5.3.1..v6.0.0) - 2026-09-01

### 🚀 Features
- **(engine)** 用 throttle 串联 FS debounce 并拒绝 cooldown_ms · ([`4409234`](https://github.com/layenbrank/corex/commit/440923454ec6ea79107bd79690cae2deebd7beb0)) · lh


### 🐛 Bug Fixes
- **(cli)** 对齐 typed AuditEntry 写入路径 · ([`6db350e`](https://github.com/layenbrank/corex/commit/6db350efcf488b7ab6b1a26abced4bddcf7f289d)) · lh
- **(engine)** 修复 watch 竞态并在 cron 退出时 unregister · ([`0b2de70`](https://github.com/layenbrank/corex/commit/0b2de70080009e084d44df57e40ad6fe6dc9c6d1)) · lh


### 📚 Documentation
- 同步 find_*、throttle_ms 与审计字段说明 · ([`b6ffa50`](https://github.com/layenbrank/corex/commit/b6ffa5020b424cb0235da0c0d372f3896e40c128)) · lh


### ♻️ Refactoring
- **(core)** 提供稳定错误 kind 并重命名 ActionStore 查询 API · ([`1bdf6d8`](https://github.com/layenbrank/corex/commit/1bdf6d879221b9234c64f8c26e93ae2884e707bd)) · lh
- **(core)** 将 get_variable/get_path 重命名为 find_* · ([`c9b9859`](https://github.com/layenbrank/corex/commit/c9b9859e3fb39cdee533fd0800136dc6811a6d2f)) · lh
- **(engine)** 用 typed error 驱动 audit/history 与 on_error · ([`d6e9d0b`](https://github.com/layenbrank/corex/commit/d6e9d0b263d49f24877454748052e8585e7b43bd)) · lh


### 🎨 Style
- 对工作区 Rust 源码统一 rustfmt · ([`c2ea6fc`](https://github.com/layenbrank/corex/commit/c2ea6fc0bccad19344fdd13fb5107bb81d035f7c)) · lh


### 📦 Release
- **(release)** bump version to 6.0.0 · ([`052c5a1`](https://github.com/layenbrank/corex/commit/052c5a1e6c2dd9325b3ba9a3f5397d51ff97e250)) · lh


### 🧰 Tooling
- **(tooling)** 引入 pre-commit、cargo-deny、typos 与 git-cliff · ([`a9218cd`](https://github.com/layenbrank/corex/commit/a9218cdf23ab0f5388c8e028af4b4f69f1e5e75c)) · lh

---
## [5.3.1](https://github.com/layenbrank/corex/compare/v5.3.0..v5.3.1) - 2026-09-01

### 🐛 Bug Fixes
- **(registry)** Windows 启动进程时抑制控制台闪窗 · ([`11d283f`](https://github.com/layenbrank/corex/commit/11d283fc8945148ff142975bf73119f940f585a7)) · lh


### 📦 Release
- **(release)** bump workspace to 5.3.1 · ([`d51352f`](https://github.com/layenbrank/corex/commit/d51352fe2055d9f2df8aaf37e0d07a006cb45ba1)) · lh

---
## [5.3.0](https://github.com/layenbrank/corex/compare/v5.2.0..v5.3.0) - 2026-09-01

### 🚀 Features
- **(cron)** 支持触发器与运行时默认时区 · ([`56f25b8`](https://github.com/layenbrank/corex/commit/56f25b8b83c5486af161c2ddec9ebabc0c6957db)) · lh


### 📚 Documentation
- 补充 cron 表达式参考并说明时区配置 · ([`94b566f`](https://github.com/layenbrank/corex/commit/94b566fbe00e917452866741dac7a95d6389f431)) · lh


### 📦 Release
- **(release)** bump workspace to 5.3.0 · ([`46761dc`](https://github.com/layenbrank/corex/commit/46761dc765367d73c560b32bb93096d68b699cbb)) · lh

---
## [5.2.0](https://github.com/layenbrank/corex/compare/v5.1.0..v5.2.0) - 2026-08-29

### 🚀 Features
- **(file)** 统一 file/dir CRUD 并提供迷你 IDE 编辑面 · ([`51de096`](https://github.com/layenbrank/corex/commit/51de09673f6bc8c5ee037742086f6c3e68ffe3f1)) · layen
- **(ipc)** 优先可写 exe 目录并统一端点命名 · ([`c16bf46`](https://github.com/layenbrank/corex/commit/c16bf46c26d6633c6622cb45d20bab36d3767bfb)) · layen
- **(registry)** 拆分 UI 模块并补齐 PC 自动化 Action · ([`f8bbee8`](https://github.com/layenbrank/corex/commit/f8bbee8b8d2fa26f6779edc9e673026b7d5ca5bd)) · layen


### 📚 Documentation
- 同步 file 迷你 IDE 与 PC 自动化说明 · ([`2053d1c`](https://github.com/layenbrank/corex/commit/2053d1c0a3caa4baeec8a2571b9c25a9c526fb1d)) · layen


### 📦 Release
- **(release)** bump workspace to 5.2.0 · ([`39a3284`](https://github.com/layenbrank/corex/commit/39a3284d523842402e0c6bc39716c14958a55b9e)) · layen

---
## [5.1.0](https://github.com/layenbrank/corex/compare/v5.0.0..v5.1.0) - 2026-08-28

### 🚀 Features
- **(cli)** watch/cron 支持 attach、logs 与指令名操作 · ([`888921e`](https://github.com/layenbrank/corex/commit/888921eba626d8eabcffd4ae7a9aabee12f8d708)) · lh
- **(cli)** 将 watch/cron start 合并为 run · ([`6422b99`](https://github.com/layenbrank/corex/commit/6422b9912ab34418049d9759fa9e2f508a0a902e)) · lh
- **(engine)** supervisor 启动时解析 watch/cron 占位符 · ([`05004fd`](https://github.com/layenbrank/corex/commit/05004fd79d69c55d7f362ce75d084194eef940a7)) · lh
- **(engine)** job 按指令名解析并写入 supervisor 日志 · ([`c40d7ee`](https://github.com/layenbrank/corex/commit/c40d7ee78c775f4cb2f25d10a86cff32afa6a08c)) · lh
- **(engine)** 强化 supervisor 身份校验与 watch 事件管道 · ([`a708728`](https://github.com/layenbrank/corex/commit/a7087285a0da5e9e155278da4f9ceddfabd0ee38)) · lh


### 📚 Documentation
- **(examples)** 补充单 Action 示例与公网可跑指令 · ([`d6471ec`](https://github.com/layenbrank/corex/commit/d6471ecdb0248a4289a4e1332951578dc9379f47)) · lh
- 更新 watch/cron CLI 使用说明 · ([`951e880`](https://github.com/layenbrank/corex/commit/951e880d68f6ae35f67a506a20766d571aed9420)) · lh
- 同步 supervisor/watch 架构与 CLI 变更说明 · ([`4647302`](https://github.com/layenbrank/corex/commit/4647302c4987320516f2ec541bf64441cd05860d)) · lh
- 按用途分层并汉化文档导航 · ([`1675212`](https://github.com/layenbrank/corex/commit/16752120e3f609db10551195a13433a0f58b9a26)) · lh


### 📦 Release
- **(release)** bump workspace to 5.1.0 · ([`7f9d245`](https://github.com/layenbrank/corex/commit/7f9d245ff9b050b1e5286f2f990c4b75a50a82df)) · lh

---
## [5.0.0](https://github.com/layenbrank/corex/compare/v2.1.5..v5.0.0) - 2026-08-27

### 🚀 Features
- **(capture)** 重构截图模块为通用捕获模块 · ([`ef18243`](https://github.com/layenbrank/corex/commit/ef1824371576578936ebae73afc37c5ade1cf123)) · layen
- **(capture)** 通过格式和质量选项增强截图功能 · ([`79fd740`](https://github.com/layenbrank/corex/commit/79fd740a9755c9d5a70ac0ef8efd0f458dc4cbc9)) · layen
- **(cli)** add v5 directive runner and REPL updates · ([`843d36d`](https://github.com/layenbrank/corex/commit/843d36d5ce2d4578dfb77b4df3b79b6f0fc95c82)) · lh
- **(cli)** 新增 corex ui 交互式探针命令 · ([`ada7d3e`](https://github.com/layenbrank/corex/commit/ada7d3edb170dcd876bcd6fad9b6c381fd636385)) · layen
- **(core)** add path confinement, ui session, and v5 helpers · ([`e0246de`](https://github.com/layenbrank/corex/commit/e0246ded1e65e33e78e06fc02a4bd32920a8d092)) · lh
- **(core)** 新增 UI 运行时配置与选择器链上限 · ([`3050831`](https://github.com/layenbrank/corex/commit/3050831aa695a41682bac9c543abc7a4a5f225af)) · layen
- **(daemon)** auth token, path confinement, and full config load · ([`6715ac3`](https://github.com/layenbrank/corex/commit/6715ac31295914a80f98bce068e21a333425ca9a)) · Cursor Agent
- **(daemon)** align invoke path with v5 runtime config · ([`6c9df83`](https://github.com/layenbrank/corex/commit/6c9df83350548ea9daaae579f5b93297b4f85079)) · lh
- **(daemon)** 从 corex.toml 接入运行时 UI 覆盖项 · ([`1eea316`](https://github.com/layenbrank/corex/commit/1eea3166795f0dd830230cc27f417a47827663a3)) · layen
- **(engine)** concurrent parallel steps with context merge · ([`f12b9e6`](https://github.com/layenbrank/corex/commit/f12b9e674329116e7822d4478bb756b74a5c8b88)) · Cursor Agent
- **(engine)** add input defaults, audit trail, and v5 pipeline · ([`7cb6cac`](https://github.com/layenbrank/corex/commit/7cb6cac655dbf91aa9610856b5aa77baf411abd5)) · lh
- **(enterprise)** P0–P3 门禁对齐、路径沙箱与 history 收敛 · ([`04f2113`](https://github.com/layenbrank/corex/commit/04f2113bfd0fbf10841c9a2acc0972f6a01d0e1f)) · Cursor Agent
- **(http)** 以 http.send 替换 http.request 并扩展请求参数 · ([`60b6dae`](https://github.com/layenbrank/corex/commit/60b6daef7d630c79ff4550e00466e062d3f8062e)) · lh
- **(morph)** 添加PDF页面垂直堆叠功能 · ([`cc39fbf`](https://github.com/layenbrank/corex/commit/cc39fbff94467bdd45edfd2ac74434e581350554)) · layen
- **(registry)** unify process launch and Windows UI automation · ([`a620d42`](https://github.com/layenbrank/corex/commit/a620d427b395694888824bfc88692ba527580d2e)) · lh
- **(registry)** 增强 UI 元素检测并新增 probe/pick 探针 · ([`d7e3075`](https://github.com/layenbrank/corex/commit/d7e30756291e2d1b3c947f7fb3e16867572e9164)) · layen
- **(shell)** shell.run 执行时实时输出 stdout/stderr · ([`d109955`](https://github.com/layenbrank/corex/commit/d1099553e60c7816149c6b4d889900ff7769ec91)) · lh
- **(triggers)** watch/cron 触发器、supervisor 与 CLI 管理 · ([`36cd4df`](https://github.com/layenbrank/corex/commit/36cd4df86aecfb2c894d12b457bc32213bb8e629)) · lh
- **(ui)** 企业级 UI Inspector 双模式 CLI + pick 修复 · ([`f3c5145`](https://github.com/layenbrank/corex/commit/f3c51457bbce3532e568bf06f2dd616b4380ea55)) · Cursor Agent
- scaffold corex enterprise architecture (v4 workspace) · ([`1a4c9c6`](https://github.com/layenbrank/corex/commit/1a4c9c68c10d6862a7f5cd21a82ae414d1b0401a)) · Cursor Agent
- P3 WASM host skeleton + P5 hardening, docs, and CI · ([`14a534b`](https://github.com/layenbrank/corex/commit/14a534b4cc187cbd9880247e8ae0b6e62a2ac823)) · Cursor Agent
- Windows Named Pipe IPC, CLI REPL, and monolith cleanup · ([`b980469`](https://github.com/layenbrank/corex/commit/b9804696a5e5a1266d4135c3097d9c4a34fa5f8b)) · Cursor Agent


### 🐛 Bug Fixes
- **(capture)** xcap 启用 wgc feature 修复 HiDPI 截图模糊 · ([`4ea747d`](https://github.com/layenbrank/corex/commit/4ea747d18b57999c892039f55ee516fe68719954)) · layen
- **(cli)** treat missing auth token as daemon stopped · ([`d4e2b3a`](https://github.com/layenbrank/corex/commit/d4e2b3a52e5038448b22ba4ebcc64a7b0207cab2)) · Cursor Agent
- **(core)** Windows 路径输出统一使用平台分隔符 · ([`b8eddf0`](https://github.com/layenbrank/corex/commit/b8eddf05846891d271e86f15e924f425e0dd8262)) · lh
- **(ipc)** pass Path to connect_by_path for ToWtf16 on Windows · ([`cceded9`](https://github.com/layenbrank/corex/commit/cceded919941e9fb66a670b2a7580997e25406fa)) · Cursor Agent
- **(ipc)** centralize platform data directory · ([`116fc09`](https://github.com/layenbrank/corex/commit/116fc09e62662114b51362c21c2e7da96c90bab4)) · lh
- **(registry)** drop suggest.bing and adapt builtins to new deps · ([`2e358ec`](https://github.com/layenbrank/corex/commit/2e358ec3db5a454365d94d3b8ac2ed8ee70ccaee)) · lh
- **(skill)** include auth_token in IPC Invoke template · ([`125541b`](https://github.com/layenbrank/corex/commit/125541b16967d64b1e9bc9e7dcfc1798b775f110)) · Cursor Agent
- **(ui)** 修复 Windows 上 ui_probe Tree 格式的 E0382 部分移动 · ([`6e80eda`](https://github.com/layenbrank/corex/commit/6e80eda66564f5bdf1f706b9b7ccb6f5d13c2961)) · Cursor Agent
- **(ui)** 落实 code review 企业门禁与桌面/CLI 行为 · ([`1156961`](https://github.com/layenbrank/corex/commit/115696123f93d3dce556d46b8c1b3ae12b93350b)) · Cursor Agent
- **(ui)** Tree 格式路径将 Value 声明为 mut · ([`03ae1e5`](https://github.com/layenbrank/corex/commit/03ae1e532d7e2f05e9c38b1872b8cd1902572803)) · Cursor Agent
- **(ui)** FindWindowExW 传 HWND 而非 Option<HWND> · ([`0c1330e`](https://github.com/layenbrank/corex/commit/0c1330e689b8b7a0440d3158fb1a2b337339a681)) · Cursor Agent
- **(windows)** 剥离 launch 路径的 /?\ 前缀 · ([`4d065b5`](https://github.com/layenbrank/corex/commit/4d065b57743ca6e87de2b5f3b30d21067a82aa8a)) · Cursor Agent
- compile registry full+wasm with migrated builtins · ([`6ff4069`](https://github.com/layenbrank/corex/commit/6ff4069481d5a74a9d648c63bc69ca9b51ba7bbf)) · Cursor Agent
- harden IPC/engine behavior and align v4 documentation · ([`efec776`](https://github.com/layenbrank/corex/commit/efec776305d701af5ec1eb1e3dc51994c0ede977)) · Cursor Agent


### 📚 Documentation
- sync add-module skill copies and record test results · ([`da3affa`](https://github.com/layenbrank/corex/commit/da3affa54d46b5c11f252760ac9b5bf9b0ba1ddf)) · Cursor Agent
- add v5 directive guides and enterprise compliance · ([`3e5b54b`](https://github.com/layenbrank/corex/commit/3e5b54b4001274565693b4c3f14de37b9b358e77)) · lh
- 补充 corex ui 探针与运行时 UI 预设文档 · ([`4259c23`](https://github.com/layenbrank/corex/commit/4259c230b9792a0dc0d0f6cee4dc3196f00222dd)) · layen
- v5 文档、示例与插件说明更新 · ([`5ee6d07`](https://github.com/layenbrank/corex/commit/5ee6d078231dac145ef0534b680e2017a9887e3e)) · lh


### ♻️ Refactoring
- **(engine)** 统一默认值辅助函数命名为 init_* · ([`e63db39`](https://github.com/layenbrank/corex/commit/e63db3913107dbbf9fb3a818616c536c28ff7654)) · layen
- **(ipc)** 将 default_endpoint 重命名为 platform_endpoint · ([`ed5bd6e`](https://github.com/layenbrank/corex/commit/ed5bd6e0729443e357f8d9c7b6e8904446f256f5)) · layen


### 🔧 Miscellaneous
- **(config)** add enterprise runtime profile defaults · ([`99bf700`](https://github.com/layenbrank/corex/commit/99bf700f8d9176f886cfe1c83c74a4c273205888)) · lh
- **(config)** 将 default.toml 更名为 corex.toml · ([`ba7f310`](https://github.com/layenbrank/corex/commit/ba7f310177963adf3d6bb5c064fdd864407aef01)) · layen
- **(examples)** migrate shortcuts to directives layout · ([`8529570`](https://github.com/layenbrank/corex/commit/852957069548dba6519fb994d31a2f1b5cf4138b)) · lh
- **(examples)** 新增 Win11 记事本 UI 冒烟测试 directive · ([`6396caa`](https://github.com/layenbrank/corex/commit/6396caa2f70bcafc075e9633146f09ff3e27f1aa)) · layen
- **(plans)** 记录 UI 元素点击选择实现计划 · ([`ac4d52c`](https://github.com/layenbrank/corex/commit/ac4d52c03cee20fc6a04081a15fd439198c11bdb)) · layen
- **(skills)** update corex-add-module for directive v5 · ([`2e4e4c9`](https://github.com/layenbrank/corex/commit/2e4e4c9b9a669fd472c93522d6a17e8e5f86971c)) · lh
- **(windows)** 升级 windows crate 至 0.62.2 · ([`f78195e`](https://github.com/layenbrank/corex/commit/f78195e64b4b4daf68dd7d7d9d66e12d2ffd3d74)) · Cursor Agent
- **(windows)** 按 act-* 拆分 windows features · ([`ec93dc1`](https://github.com/layenbrank/corex/commit/ec93dc1f24014887b63565bcabafb750312c414f)) · Cursor Agent
- 去掉 launch 中无用的 mut · ([`62add95`](https://github.com/layenbrank/corex/commit/62add95bb84373f89e674871b8a068abb625d475)) · Cursor Agent

---
## [2.1.5](https://github.com/layenbrank/corex/compare/v2.1.4..v2.1.5) - 2026-08-07

### 🐛 Bug Fixes
- **(serve)** Named Pipe 握手失败时重试而非退出 · ([`c8411d8`](https://github.com/layenbrank/corex/commit/c8411d8504ed97b9fd6b341399a59216eb476835)) · lh


### 🔧 Miscellaneous
- bump version to 2.1.5 for tag release · ([`a7a8ebd`](https://github.com/layenbrank/corex/commit/a7a8ebd26135881d7a30fabb61d376f44b5dbccc)) · lh

---
## [2.1.4](https://github.com/layenbrank/corex/compare/v2.1.2..v2.1.4) - 2026-08-06

### 🚀 Features
- **(morph)** 对齐 IPC 短字段并补页整理操作 · ([`ee6d83d`](https://github.com/layenbrank/corex/commit/ee6d83dccbc8de426968809efad25ee8f137b5be)) · layen


### 🐛 Bug Fixes
- **(pdfium)** 抽出独立构建辅助 crate · ([`1ac4949`](https://github.com/layenbrank/corex/commit/1ac4949e2a8a198225321480892016c9a785c712)) · layen


### 🔧 Miscellaneous
- bump version to 2.1.3 for tag release · ([`ed23b2f`](https://github.com/layenbrank/corex/commit/ed23b2fe99b1d97130099b008fde5230f709a0d9)) · layen
- bump version to 2.1.4 for tag release · ([`fe069c5`](https://github.com/layenbrank/corex/commit/fe069c5abb1d27cdf0e87fd2ce033ee4ae2d56a0)) · layen

---
## [2.1.2](https://github.com/layenbrank/corex/compare/v2.1.1..v2.1.2) - 2026-08-05

### 🐛 Bug Fixes
- **(invoke)** 按 feature 门控 InvokeContext 的 pipeline/serve 字段 · ([`3304ddb`](https://github.com/layenbrank/corex/commit/3304ddb2e3a88df8ae572d7cecc5fd4c243e51df)) · lh
- **(pdfium)** 钉死绑定版本 7881 并与 DLL 资产对齐 · ([`58b738f`](https://github.com/layenbrank/corex/commit/58b738f17cd597fc95f2fbce0949caa3a8dca135)) · lh


### 🔧 Miscellaneous
- bump version to 2.1.2 for tag release · ([`c6677e0`](https://github.com/layenbrank/corex/commit/c6677e0f9ae1b4e5ca611bb6ae66a24bd9d3ade1)) · lh

---
## [2.1.1](https://github.com/layenbrank/corex/compare/v2.1.0..v2.1.1) - 2026-08-05

### 🐛 Bug Fixes
- **(ci)** 修复发布打包步骤的 PowerShell 变量插值 · ([`c658caf`](https://github.com/layenbrank/corex/commit/c658caf9fbba4dede5b472bc05315da0944db8e4)) · lh
- **(exec)** 优先使用 pwsh 执行 ps1 脚本 · ([`73129da`](https://github.com/layenbrank/corex/commit/73129da3ce6fcc6f28e913ac376cb9eb5f4fe284)) · lh


### 🤖 CI
- 强化 Windows x64 企业级发布流程 · ([`a97df67`](https://github.com/layenbrank/corex/commit/a97df67a1e1f52ce5b1a35e570a1d98155253ea7)) · lh


### 🔧 Miscellaneous
- **(cursor)** 升级 planning-with-files 至 3.9.0 · ([`23111a1`](https://github.com/layenbrank/corex/commit/23111a1fc8c71e304507ba7a89d7ec4ff091e088)) · lh
- bump version to 2.1.1 for tag release · ([`aeb408b`](https://github.com/layenbrank/corex/commit/aeb408b4ffb46543379194902637dce8ca551e01)) · layen

---
## [2.1.0](https://github.com/layenbrank/corex/compare/v2.0.6..v2.1.0) - 2026-07-27

### 🚀 Features
- 增强脚本执行功能，支持实时输出流处理 · ([`aaf0f44`](https://github.com/layenbrank/corex/commit/aaf0f4492969b02da16499663533be95d16ccb3b)) · lh
- 添加 engine 模块以支持 Bing 搜索建议和生成 CVID · ([`efc2b10`](https://github.com/layenbrank/corex/commit/efc2b102a70d3c349ed1675983d78b692ddcfcff)) · layen


### 🐛 Bug Fixes
- 移除导致 CI 失败的 notify_flood_probe · ([`3e5ff7b`](https://github.com/layenbrank/corex/commit/3e5ff7be28335ba50da5f0079ca4a9429a034b65)) · lh


### ♻️ Refactoring
- 重构模块架构，优化参数解析与命名约定 · ([`d8e6f22`](https://github.com/layenbrank/corex/commit/d8e6f226ca004ea0eee42efc9e2737b163f980b5)) · lh


### 🔧 Miscellaneous
- 更新版本号至 2.0.7，优化 Cargo.toml 格式 · ([`0290faa`](https://github.com/layenbrank/corex/commit/0290faa11dafbce5b323a95e7e71c5098f20d7da)) · lh
- 移除不再使用的批处理和配置文件 · ([`97e7fdc`](https://github.com/layenbrank/corex/commit/97e7fdc3995be156049ed74e65b85d9fe33f1e00)) · lh
- 更新版本号至 2.1.0，调整 Cargo.toml 配置 · ([`0480587`](https://github.com/layenbrank/corex/commit/04805879688ce73e325a2d648f501422cecd4a76)) · layen

---
## [2.0.6](https://github.com/layenbrank/corex/compare/v2.0.5..v2.0.6) - 2026-07-13

### 🚀 Features
- 添加冷却时间配置以优化 watch 功能 · ([`40381ec`](https://github.com/layenbrank/corex/commit/40381ecdbd8817dccd3fd498aad3b6f9506c8353)) · lh
- 移除 Handlebars 依赖并引入 exec 模块 · ([`1eff59a`](https://github.com/layenbrank/corex/commit/1eff59a30a5c8f8c6ddc37926ff4dd75b6a07038)) · lh

---
## [2.0.5](https://github.com/layenbrank/corex/compare/v2.0.4..v2.0.5) - 2026-07-13

### 🚀 Features
- 增强变量解析功能，支持嵌套引用 · ([`182b5b3`](https://github.com/layenbrank/corex/commit/182b5b3f5de65cb8e8fcd19fbbdf6f13c979b279)) · lh

---
## [2.0.4](https://github.com/layenbrank/corex/compare/v2.0.3..v2.0.4) - 2026-07-12

### 🚀 Features
- 增强 PDFium 支持与 CI/CD 工作流 · ([`8615323`](https://github.com/layenbrank/corex/commit/86153231ddd843f1f4a2a7d3db50e2c5bd128f9a)) · layen

---
## [2.0.3](https://github.com/layenbrank/corex/compare/v2.0.2..v2.0.3) - 2026-07-11

### 🔧 Miscellaneous
- 更新 Cargo.toml，调整版本和格式 · ([`bebfbe2`](https://github.com/layenbrank/corex/commit/bebfbe29ca29d2c0e50995f0160aec47c60296dc)) · layen
- 更新依赖版本以提升稳定性和安全性 · ([`f53b846`](https://github.com/layenbrank/corex/commit/f53b84674dca97798b6e038ee5b2a2fb3a5591fd)) · layen
- 更新 CI/CD 工作流以使用最新的 GitHub Actions 版本 · ([`e4f1ab9`](https://github.com/layenbrank/corex/commit/e4f1ab97eaa96c477cd5060b12824eb661aba532)) · layen

---
## [2.0.2](https://github.com/layenbrank/corex/compare/v2.0.1..v2.0.2) - 2026-07-10

### 🚀 Features
- 重命名 corex-shot 为 corex-capture，优化模块结构 · ([`7db7711`](https://github.com/layenbrank/corex/commit/7db7711bb8a7462b7fe7c97ada425c5d7e62e943)) · layen

---
## [2.0.1](https://github.com/layenbrank/corex/compare/v2.0.0..v2.0.1) - 2026-07-10

### 🔧 Miscellaneous
- 更新 CI/CD 配置以支持 sccache · ([`e42c402`](https://github.com/layenbrank/corex/commit/e42c40250bcea474159daa1cacff17f519c86263)) · lh

---
## [2.0.0](https://github.com/layenbrank/corex/compare/v1.0.1..v2.0.0) - 2026-07-10

### 🚀 Features
- **(generate)** 添加文件生成支持，新增模板处理功能及相关参数 · ([`188db37`](https://github.com/layenbrank/corex/commit/188db37edc88fd44519dbda09240d4ab81f14cec)) · lh
- 重构压缩和图像处理任务 · ([`a6d0399`](https://github.com/layenbrank/corex/commit/a6d0399a84cab2c54a1fd4aa5208554242111062)) · lh
- 添加 corex-serve 和 corex-shot 模块，更新依赖和文档 · ([`b0716b2`](https://github.com/layenbrank/corex/commit/b0716b2237d08a7b6d338e6d038ec0c403b2a5ec)) · lh
- 添加文档和任务计划文件，记录 Corex 项目进展与发现 · ([`8e8a708`](https://github.com/layenbrank/corex/commit/8e8a7089ca3d8523d5ab0f62ce532544739ec38c)) · lh
- 更新 .gitignore 和新增 IPC 示例 · ([`09f5f9b`](https://github.com/layenbrank/corex/commit/09f5f9b34af951778417adb00a20a8a376db0323)) · layen
- 更新文档与示例，增强 Corex 与 Tauri 集成 · ([`ab1613c`](https://github.com/layenbrank/corex/commit/ab1613ca29eeab25c805ba452cc06985d91e1b3f)) · lh
- 更新依赖和文档，重构 Corex 项目结构 · ([`a447b5b`](https://github.com/layenbrank/corex/commit/a447b5b313fd19fbfd5ce22cdb1a67b1e2e87c70)) · lh

---
## [1.0.1](https://github.com/layenbrank/corex/compare/v1.0.0..v1.0.1) - 2026-06-12

### 🔧 Miscellaneous
- **(pipelines)** 优化流水线路径配置与调度时间 · ([`447422a`](https://github.com/layenbrank/corex/commit/447422a34527d9a633ce9366556b66a695d5df00)) · lh

---
## [1.0.0](https://github.com/layenbrank/corex/compare/v0.2.9..v1.0.0) - 2026-06-11

### 🚀 Features
- 添加压缩任务支持，更新配置和调度逻辑 · ([`7f2f5b3`](https://github.com/layenbrank/corex/commit/7f2f5b368b5460805773336c66c8ed9dac43d3ee)) · lh
- 更新依赖版本，添加 UUID 生成任务支持，优化调度逻辑 · ([`cf3a3df`](https://github.com/layenbrank/corex/commit/cf3a3dfbbc56a4e65dfafda24c723f9d464cd82d)) · lh
- 更新依赖版本，删除无用的项目设置文件 · ([`3846c81`](https://github.com/layenbrank/corex/commit/3846c81761987479a08291edf4290c955972b3c7)) · lh
- 更新依赖版本，重构路径验证和忽略处理逻辑，优化代码结构 · ([`7598646`](https://github.com/layenbrank/corex/commit/75986467e8877d9e3ca5a16ed13e0f1c14af6f98)) · lh


### ♻️ Refactoring
- **(corex)** 重构核心库并优化命令行架构 · ([`752380f`](https://github.com/layenbrank/corex/commit/752380f612a72bc6aa6d0448f7d8c8abd5d204c9)) · lh
- **(schedule)** 重构任务调度器支持流水线及步骤执行 · ([`95171c3`](https://github.com/layenbrank/corex/commit/95171c360f2c86b57f9033d9e37b467eec5a06f6)) · lh


### 🔧 Miscellaneous
- 删除 Visual Studio 相关配置文件和索引，清理项目目录 · ([`874929d`](https://github.com/layenbrank/corex/commit/874929dcd79563d3e8bdc12beded4a5fa80b6227)) · lh

---
## [0.2.9](https://github.com/layenbrank/corex/compare/v0.2.8..v0.2.9) - 2026-05-14

### 🚀 Features
- 更新 README.md，完善环境配置和参数说明，添加定时任务功能示例 · ([`f6ef714`](https://github.com/layenbrank/corex/commit/f6ef714603d11865114de5ff750063ab41215a93)) · lh
- 更新压缩打包示例，修正输出文件名和版本格式 · ([`7b026e0`](https://github.com/layenbrank/corex/commit/7b026e03275e3080670c62c96a4c46cd09038267)) · lh
- 更新压缩打包功能，完善版本信息文件生成及示例 · ([`0de80e6`](https://github.com/layenbrank/corex/commit/0de80e67e8e2f0d0ef6cadb19e998a90708faece)) · lh

---
## [0.2.8](https://github.com/layenbrank/corex/compare/v0.2.7..v0.2.8) - 2026-05-11

### 🚀 Features
- 在 Rust 编译配置中添加单一代码生成单元以提升优化效果 · ([`7ef0803`](https://github.com/layenbrank/corex/commit/7ef0803c74492bdd96396ac5a84088c9361ade36)) · lh
- 添加支持命令行界面 (CLI) 的压缩模块 · ([`e199374`](https://github.com/layenbrank/corex/commit/e19937442e08aff120fcfa49b0b8aa5f648f9416)) · lh
- 添加时间戳功能并生成版本文件，更新依赖项 · ([`641c63d`](https://github.com/layenbrank/corex/commit/641c63d782770a6806d77977bdaa08bc0e2529c6)) · lh
- 更新 README.md，添加压缩打包功能说明及示例 · ([`e0a737a`](https://github.com/layenbrank/corex/commit/e0a737a04b00fc94aba0af6a24017032154bb68f)) · lh

---
## [0.2.7](https://github.com/layenbrank/corex/compare/v0.2.6..v0.2.7) - 2026-01-08

### 🚀 Features
- 更新项目描述为 corex-cli · ([`9995fa6`](https://github.com/layenbrank/corex/commit/9995fa60b245329bbb97db03b13950a9afcfdd20)) · lh
- 添加扫描功能，支持目录和文件的扫描 · ([`d5a467f`](https://github.com/layenbrank/corex/commit/d5a467f7ffd7e05c202f0404ac8027b12c6a4275)) · lh
- feat: 添加 bootstrap 功能，支持环境变量的插入和强制更新 · ([`6b221a5`](https://github.com/layenbrank/corex/commit/6b221a5648047d5aea7f7cf37743a2aee41ae16b)) · lh
- 添加 sysinfo 依赖并实现操作系统信息扫描功能 · ([`6dec49d`](https://github.com/layenbrank/corex/commit/6dec49d42af4e1569e4c3b520123bb54c879d434)) · lh
- 添加 .cargo/config.toml 配置，更新 .gitignore，新增 VSCode 任务，更新依赖版本，调整代码结构 · ([`3a91d62`](https://github.com/layenbrank/corex/commit/3a91d62c8c8435886d9f0514fde8afed4866a71b)) · lh
- 添加 thiserror 依赖并重构清理功能，更新 VS 配置文件和索引 · ([`2fc7ec5`](https://github.com/layenbrank/corex/commit/2fc7ec523563cf30aae57a359159cea9ad13203c)) · lh
- 更新 Scrub 任务，添加递归参数并优化代码格式 · ([`9437214`](https://github.com/layenbrank/corex/commit/9437214eb01c0402d0e6126cc7fb4b6e41bc868a)) · lh
- 重构 Scrub 功能，支持异步删除，优化命令行参数，更新依赖 · ([`1b32e7d`](https://github.com/layenbrank/corex/commit/1b32e7dd5a3ee1db1914a6428604b91d6c14a263)) · lh


### 🐛 Bug Fixes
- 修正变量名一致性，确保文件名变量在整个函数中保持一致 · ([`5891db5`](https://github.com/layenbrank/corex/commit/5891db5076779e8510b37c7cd730acc634e11900)) · lh

---
## [0.2.6](https://github.com/layenbrank/corex/compare/v0.2.5..v0.2.6) - 2025-10-26

### 🚀 Features
- 添加用户目录配置文件检查，确保任务配置有效 · ([`b639a2b`](https://github.com/layenbrank/corex/commit/b639a2bdf871eb98392061cbd102c21355d683e1)) · lh
- feat：重构项目结构并添加清理功能 · ([`8c8e6da`](https://github.com/layenbrank/corex/commit/8c8e6da5952dc9ef2d87ac0ff9a892a25ffc6cbe)) · lh

---
## [0.2.5](https://github.com/layenbrank/corex/compare/v0.2.4..v0.2.5) - 2025-10-19

### 🚀 Features
- feat：初始化 corex 项目结构和配置 · ([`7aa7d25`](https://github.com/layenbrank/corex/commit/7aa7d2511a3f5d0c6c565746f541c79e1d27e0c8)) · lh

---
## [0.2.4](https://github.com/layenbrank/corex/compare/v0.2.3..v0.2.4) - 2025-08-20

### 🚀 Features
- 更新发布工作流，添加提交信息获取和通知功能；重构文件处理和进度显示模块 · ([`b52c35e`](https://github.com/layenbrank/corex/commit/b52c35ec713e9f8431da734672a46e138e63b7fe)) · 李贺


### 📚 Documentation
- 更新 README.md，重构环境配置和功能说明，优化文档结构和示例 · ([`4b10d78`](https://github.com/layenbrank/corex/commit/4b10d78842482c47acc14369c0a94508b024ae3c)) · 李贺

---
## [0.1.1](https://github.com/layenbrank/corex/tree/v0.1.1) - 2025-08-15

### 🌀 Other
- copy 命令行工具 · ([`1011a85`](https://github.com/layenbrank/corex/commit/1011a85b83a8ebee2114593cc28669872c122ae5)) · 李贺
- Refactor project structure and implement notification system · ([`693963d`](https://github.com/layenbrank/corex/commit/693963dea6b28c3e02540f9ee8735cfca4df21ab)) · 李贺
- Refactor notification system and reorganize project structure · ([`250d829`](https://github.com/layenbrank/corex/commit/250d829b9345dd767430a816aa0822657e587098)) · 李贺
- fluxor.yml · ([`322cb9c`](https://github.com/layenbrank/corex/commit/322cb9cb8c1e91f0b0a0b47e0014ae4c872fa846)) · layenbrank
- Remove legacy notification examples and related files to streamline the project structure and focus on the updated notification system. This includes deleting old test files, configuration files, and XML templates that are no longer in use. · ([`fc89b31`](https://github.com/layenbrank/corex/commit/fc89b313725223dd1b0ce38ed5ad6b877f9a16e8)) · 李贺

[15.0.0]: https://github.com/layenbrank/corex/compare/v14.0.0..v15.0.0
[14.0.0]: https://github.com/layenbrank/corex/compare/v13.2.0..v14.0.0
[13.2.0]: https://github.com/layenbrank/corex/compare/v13.1.0..v13.2.0
[13.1.0]: https://github.com/layenbrank/corex/compare/v13.0.0..v13.1.0
[13.0.0]: https://github.com/layenbrank/corex/compare/v12.1.0..v13.0.0
[12.1.0]: https://github.com/layenbrank/corex/compare/v12.0.0..v12.1.0
[12.0.0]: https://github.com/layenbrank/corex/compare/v11.0.0..v12.0.0
[11.0.0]: https://github.com/layenbrank/corex/compare/v10.0.0..v11.0.0
[10.0.0]: https://github.com/layenbrank/corex/compare/v9.0.0..v10.0.0
[9.0.0]: https://github.com/layenbrank/corex/compare/v8.1.0..v9.0.0
[8.1.0]: https://github.com/layenbrank/corex/compare/v8.0.0..v8.1.0
[8.0.0]: https://github.com/layenbrank/corex/compare/v7.1.0..v8.0.0
[7.1.0]: https://github.com/layenbrank/corex/compare/v7.0.1..v7.1.0
[7.0.1]: https://github.com/layenbrank/corex/compare/v7.0.0..v7.0.1
[7.0.0]: https://github.com/layenbrank/corex/compare/v6.1.0..v7.0.0
[6.1.0]: https://github.com/layenbrank/corex/compare/v6.0.1..v6.1.0
[6.0.1]: https://github.com/layenbrank/corex/compare/v6.0.0..v6.0.1
[6.0.0]: https://github.com/layenbrank/corex/compare/v5.3.1..v6.0.0
[5.3.1]: https://github.com/layenbrank/corex/compare/v5.3.0..v5.3.1
[5.3.0]: https://github.com/layenbrank/corex/compare/v5.2.0..v5.3.0
[5.2.0]: https://github.com/layenbrank/corex/compare/v5.1.0..v5.2.0
[5.1.0]: https://github.com/layenbrank/corex/compare/v5.0.0..v5.1.0
[5.0.0]: https://github.com/layenbrank/corex/compare/v2.1.5..v5.0.0
[2.1.5]: https://github.com/layenbrank/corex/compare/v2.1.4..v2.1.5
[2.1.4]: https://github.com/layenbrank/corex/compare/v2.1.2..v2.1.4
[2.1.2]: https://github.com/layenbrank/corex/compare/v2.1.1..v2.1.2
[2.1.1]: https://github.com/layenbrank/corex/compare/v2.1.0..v2.1.1
[2.1.0]: https://github.com/layenbrank/corex/compare/v2.0.6..v2.1.0
[2.0.6]: https://github.com/layenbrank/corex/compare/v2.0.5..v2.0.6
[2.0.5]: https://github.com/layenbrank/corex/compare/v2.0.4..v2.0.5
[2.0.4]: https://github.com/layenbrank/corex/compare/v2.0.3..v2.0.4
[2.0.3]: https://github.com/layenbrank/corex/compare/v2.0.2..v2.0.3
[2.0.2]: https://github.com/layenbrank/corex/compare/v2.0.1..v2.0.2
[2.0.1]: https://github.com/layenbrank/corex/compare/v2.0.0..v2.0.1
[2.0.0]: https://github.com/layenbrank/corex/compare/v1.0.1..v2.0.0
[1.0.1]: https://github.com/layenbrank/corex/compare/v1.0.0..v1.0.1
[1.0.0]: https://github.com/layenbrank/corex/compare/v0.2.9..v1.0.0
[0.2.9]: https://github.com/layenbrank/corex/compare/v0.2.8..v0.2.9
[0.2.8]: https://github.com/layenbrank/corex/compare/v0.2.7..v0.2.8
[0.2.7]: https://github.com/layenbrank/corex/compare/v0.2.6..v0.2.7
[0.2.6]: https://github.com/layenbrank/corex/compare/v0.2.5..v0.2.6
[0.2.5]: https://github.com/layenbrank/corex/compare/v0.2.4..v0.2.5
[0.2.4]: https://github.com/layenbrank/corex/compare/v0.2.3..v0.2.4
[0.1.1]: https://github.com/layenbrank/corex/releases/tag/v0.1.1

<!-- generated by git-cliff -->
