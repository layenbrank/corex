//! `corex create`：生成一条能跑的指令。
//!
//! `--file` 会在同一目录放一份 `directive.schema.json` 副本，编辑器用 JSON Schema 即可补全。
//!
//! 向导那条路（“只放一个动作”）还会顺带把 `permissions:` 写对：动作要求哪些权限，
//! `Action::permissions()` 旁边就有现成的答案，没必要让作者去猜。

use crate::actions;
use crate::ask;
use crate::build_registry;
use crate::library::Library;
use crate::output::outln;
use crate::schema;
use crate::usage;
use anyhow::{Context, Result, bail};
use corex_core::{ParamSchema, PermissionSet, SchemaType};
use corex_engine::Directive;
use std::path::{Path, PathBuf};

/// 模板正文里的指令名占位符。
///
/// 用 `__NAME__` 而不是 `{name}`：正文里到处是 `{{ … }}` 形式的 Jinja 表达式，
/// 让占位符与它们长得完全不像，就不必去数大括号。
const NAME_TOKEN: &str = "__NAME__";

/// 一个内置模板。
struct Blueprint {
    /// `-t` 接受的名字，也是选单里的首列
    name: &'static str,
    /// 一句话说明，出现在选单里
    summary: &'static str,
    /// YAML 正文，含 `__NAME__` 占位
    body: &'static str,
}

/// 向导里的最后一个选项：不套模板，只放一个动作。
const ONE_ACTION: &str = "只放一个动作（从注册表挑，参数逐个问）";

/// 内置模板表。加模板就往这里加一行，别处不用改。
const BLUEPRINTS: &[Blueprint] = &[
    Blueprint {
        name: "hello",
        summary: "渲染问候语并写入文件（入门）",
        body: r#"{
  "name": "__NAME__",
  "description": "渲染问候语并写入文件",
  "version": "1.0",
  "inputs": [
    {
      "name": "who",
      "description": "问候对象",
      "required": false,
      "default": "world"
    },
    {
      "name": "out",
      "description": "输出文件路径",
      "required": false,
      "default": "{{env.TEMP}}/corex-__NAME__.txt"
    }
  ],
  "permissions": {
    "filesystem": true
  },
  "steps": [
    {
      "id": "greet",
      "action": "template.render",
      "params": {
        "template": "Hello, {{ who }}!",
        "context": {
          "who": "{{input.who}}"
        }
      },
      "save_to": "message"
    },
    {
      "id": "write",
      "action": "file.write",
      "params": {
        "path": "{{input.out}}",
        "content": "{{message}}"
      },
      "save_to": "written"
    }
  ]
}
"#,
    },
    Blueprint {
        name: "http",
        summary: "发一个 HTTP 请求并取出响应",
        body: r#"{
  "name": "__NAME__",
  "description": "发一个 HTTP 请求并取出响应",
  "version": "1.0",
  "inputs": [
    {
      "name": "url",
      "description": "请求 URL",
      "required": false,
      "default": "https://api.github.com/repos/rust-lang/rust"
    }
  ],
  "permissions": {
    "network": true
  },
  "steps": [
    {
      "id": "fetch",
      "action": "http.send",
      "params": {
        "url": "{{input.url}}",
        "method": "GET",
        "timeout_ms": 15000
      },
      "save_to": "response"
    },
    {
      "id": "show",
      "action": "template.render",
      "params": {
        "template": "HTTP {{ response.status }} — {{ response.url }}",
        "context": {
          "response": "{{response}}"
        }
      },
      "save_to": "summary"
    }
  ]
}
"#,
    },
    Blueprint {
        name: "file",
        summary: "读文件 → 处理 → 另存",
        body: r#"{
  "name": "__NAME__",
  "description": "读文件 → 处理 → 另存",
  "version": "1.0",
  "inputs": [
    {
      "name": "src",
      "description": "源文件",
      "required": false,
      "default": "./README.md"
    },
    {
      "name": "dst",
      "description": "输出文件",
      "required": false,
      "default": "{{env.TEMP}}/corex-__NAME__.txt"
    }
  ],
  "permissions": {
    "filesystem": true
  },
  "steps": [
    {
      "id": "read",
      "action": "file.read",
      "params": {
        "path": "{{input.src}}"
      },
      "save_to": "text"
    },
    {
      "id": "write",
      "action": "file.write",
      "params": {
        "path": "{{input.dst}}",
        "content": "{{text}}"
      },
      "save_to": "written"
    }
  ]
}
"#,
    },
    Blueprint {
        name: "shell",
        summary: "执行一条命令并保存输出",
        body: r#"{
  "name": "__NAME__",
  "description": "执行一条命令并保存输出",
  "version": "1.0",
  "inputs": [
    {
      "name": "command",
      "description": "要执行的命令",
      "required": false,
      "default": "echo hello from corex"
    }
  ],
  "permissions": {
    "shell": true
  },
  "steps": [
    {
      "id": "run",
      "action": "shell.run",
      "params": {
        "command": "{{input.command}}"
      },
      "save_to": "result"
    }
  ]
}
"#,
    },
    Blueprint {
        name: "cron",
        summary: "定时触发（triggers.cron）",
        body: r#"{
  "name": "__NAME__",
  "description": "定时触发的骨架",
  "version": "1.0",
  "triggers": [
    {
      "type": "cron",
      "expr": "0 9 * * 1-5",
      "timezone": "local"
    }
  ],
  "steps": [
    {
      "id": "tick",
      "action": "template.render",
      "params": {
        "template": "__NAME__ 被 cron 触发了"
      },
      "save_to": "note"
    }
  ]
}
"#,
    },
    Blueprint {
        name: "watch",
        summary: "文件变化触发（triggers.watch）",
        body: r#"{
  "name": "__NAME__",
  "description": "文件变化触发的骨架",
  "version": "1.0",
  "triggers": [
    {
      "type": "watch",
      "paths": [
        "./src"
      ],
      "debounce_ms": 500,
      "throttle_ms": 1200
    }
  ],
  "steps": [
    {
      "id": "changed",
      "action": "template.render",
      "params": {
        "template": "__NAME__ 被文件变化触发了"
      },
      "save_to": "note"
    }
  ]
}
"#,
    },
];

/// 生成一条指令。
///
/// 两个落点，共用同一套模板与向导：
/// - `out = None`：写进指令库（默认，指令的真相在那）；
/// - `out = Some(dir)`：只写文件（脚手架 / 要一份能提交进仓库的 YAML），不入库。
pub(crate) fn run(
    name: Option<&str>,
    template: Option<&str>,
    force: bool,
    out: Option<&Path>,
) -> Result<()> {
    let name = match name {
        Some(name) => name.trim().to_string(),
        None if ask::is_interactive() => ask::text("指令名？", None)?.trim().to_string(),
        None => return Err(usage("需要指令名，例如 corex create hello")),
    };
    if name.is_empty() {
        return Err(usage("指令名不能为空"));
    }
    // 文件模式才写 schema 提示行：库里没有「同目录」可言，那行注释在库中就只是垃圾。
    let body = compose(&name, template, out.is_some())?;
    match out {
        Some(dir) => write_file(dir, &name, &body, force),
        None => write_library(&name, &body, force),
    }
}

/// 写文件（脚手架）：同名文件已存在时按 `--force` / 交互确认处置。
fn write_file(dir: &Path, name: &str, body: &str, force: bool) -> Result<()> {
    let path = dir.join(format!("{name}.json"));
    if path.exists() && !force {
        if !ask::is_interactive() {
            bail!("已存在: {}（要覆盖加 --force）", path.display());
        }
        if !ask::confirm(&format!("{} 已存在，覆盖它？", path.display()), false)? {
            outln!("已取消，未改动 {}", path.display());
            return Ok(());
        }
    }
    std::fs::create_dir_all(dir)?;
    // 先落 schema 副本：它写不进去就什么都别建，免得留下一个引用了空路径的文件。
    schema::seed(dir)?;
    std::fs::write(&path, body).with_context(|| format!("无法写入 {}", path.display()))?;

    outln!("已创建 {}", path.display());
    outln!("  corex directive import {}   收进指令库", path.display());
    outln!("  corex validate {} --strict", path.display());
    Ok(())
}

/// 写指令库：解析 + 过 `run` 的两道门，再落库。
fn write_library(name: &str, body: &str, force: bool) -> Result<()> {
    let library = Library::open()?;
    let directive =
        Directive::from_json_str(body).with_context(|| format!("生成的指令没能解析: {name}"))?;
    if library.exists(name)? && !force {
        if !ask::is_interactive() {
            return Err(usage(format!(
                "指令库里已有 {name}（要覆盖加 --force，或换个名字）"
            )));
        }
        if !ask::confirm(&format!("指令库里已有 {name}，覆盖它？"), false)? {
            outln!("已取消，未改动 {name}");
            return Ok(());
        }
    }
    // 与 `run` 同一个判定：写进库的指令必须跑得起来。
    library.admission()(&directive).map_err(usage)?;
    library.save(None, name, &directive)?;

    outln!("已写入指令库 {name}");
    outln!("  corex directive edit {name}   用编辑器改");
    outln!("  corex run {name}              立刻跑一遍");
    Ok(())
}

/// 决定正文：`-t` 指名了就照着来，否则在终端里问。
fn compose(name: &str, template: Option<&str>, with_schema_hint: bool) -> Result<String> {
    if let Some(spec) = template {
        return blueprint(spec, name, with_schema_hint);
    }
    if !ask::is_interactive() {
        // 非交互时用第一个模板：脚本与 CI 不该被问题卡住。
        return blueprint(BLUEPRINTS[0].name, name, with_schema_hint);
    }

    let mut labels: Vec<String> = BLUEPRINTS
        .iter()
        .map(|b| format!("{:<8} {}", b.name, b.summary))
        .collect();
    labels.push(ONE_ACTION.to_string());
    let chosen = ask::select("从哪个起点开始？", &labels)?;
    match BLUEPRINTS.get(chosen) {
        Some(found) => blueprint(found.name, name, with_schema_hint),
        None => wizard(name, with_schema_hint),
    }
}

/// 按内置模板名或一个 YAML 路径取正文。
fn blueprint(spec: &str, name: &str, with_schema_hint: bool) -> Result<String> {
    match BLUEPRINTS.iter().find(|b| b.name == spec) {
        Some(found) => Ok(head(with_schema_hint) + &found.body.replace(NAME_TOKEN, name)),
        None => copied(spec, name),
    }
}

/// 从外部 YAML 取正文：原样拷过来，只在里面有 `__NAME__` 时替换。
///
/// 不做 YAML 重写——用户给的文件是他的，`name:` 字段对不上文件名这种事，
/// 看得出来，也轮不到我们来猜。
fn copied(spec: &str, name: &str) -> Result<String> {
    let mut path = PathBuf::from(spec);
    if path.is_dir() {
        path = path.join(format!("{name}.json"));
    }
    let text = std::fs::read_to_string(&path).with_context(|| {
        format!(
            "无法读取模板 {}（内置名: {}）",
            path.display(),
            builtin_names()
        )
    })?;
    Ok(text.replace(NAME_TOKEN, name))
}

/// 向导：挑一个动作，逐个问必填参数，并把权限写对。
fn wizard(name: &str, _with_schema_hint: bool) -> Result<String> {
    let registry = build_registry();
    let actions = registry.actions();
    let labels: Vec<String> = actions
        .iter()
        .map(|meta| format!("{:<22} [{}] {}", meta.id, meta.bucket, meta.description))
        .collect();
    let chosen = ask::select("用什么动作起头？", &labels)?;
    let meta = &actions[chosen];

    let mut params = serde_json::Map::new();
    for param in &meta.params {
        if param.required {
            let answer = ask_param(param)?;
            params.insert(param.name.clone(), scalar_json(&answer, param.ty));
        }
    }
    let doc = serde_json::json!({
        "name": name,
        "description": "",
        "permissions": permissions(&registry, &meta.id),
        "steps": [{
            "id": actions::short_id(&meta.id),
            "action": meta.id,
            "params": params,
        }],
    });
    let mut text = serde_json::to_string_pretty(&doc)?;
    text.push('\n');
    Ok(text)
}

/// 按动作声明的权限要求生成 `permissions` 对象。
fn permissions(registry: &corex_registry::ActionRegistry, id: &str) -> serde_json::Value {
    let declared = registry
        .get(id)
        .map(|action| action.permissions())
        .unwrap_or(PermissionSet::NONE);
    let mut out = serde_json::Map::new();
    for kind in declared.iter() {
        out.insert(kind.name().to_string(), serde_json::Value::Bool(true));
    }
    serde_json::Value::Object(out)
}

/// 参数提示语：带上描述与类型，用户不用回去翻文档。
fn prompt(param: &ParamSchema) -> String {
    let detail = param.description.clone().unwrap_or_default();
    if detail.is_empty() {
        format!("{}（{}）", param.name, param.ty.as_str())
    } else {
        format!("{}（{}，{}）", param.name, param.ty.as_str(), detail)
    }
}

/// 按参数类型挑追问方式：密钥类不回显。
fn ask_param(param: &ParamSchema) -> Result<String> {
    match param.ty {
        SchemaType::Secret => ask::password(&prompt(param)),
        _ => ask::text(&prompt(param), None),
    }
}

/// 把用户敲的值写成 JSON 标量：数字与布尔裸写，其余当字符串。
fn scalar_json(answer: &str, ty: SchemaType) -> serde_json::Value {
    if matches!(ty, SchemaType::Int)
        && let Ok(n) = answer.parse::<i64>()
    {
        return serde_json::json!(n);
    }
    if matches!(ty, SchemaType::Float)
        && let Ok(n) = answer.parse::<f64>()
    {
        return serde_json::json!(n);
    }
    if matches!(ty, SchemaType::Bool) && matches!(answer, "true" | "false") {
        return serde_json::json!(answer == "true");
    }
    serde_json::Value::String(answer.to_string())
}

/// JSON 不支持注释；文件脚手架靠同目录的 `directive.schema.json` 做校验。
fn head(_with_schema_hint: bool) -> String {
    String::new()
}

fn builtin_names() -> String {
    BLUEPRINTS
        .iter()
        .map(|b| b.name)
        .collect::<Vec<_>>()
        .join(" / ")
}
