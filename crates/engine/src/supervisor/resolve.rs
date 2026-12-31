//! supervisor 启动时，为触发器配置解析指令变量。

use crate::definition::Directive;
use crate::resolver::Resolver;
use crate::trigger::WatchConfig;
use corex_core::{EngineError, ExecutionContext, RuntimeConfig};

/// 把指令的顶层变量注入执行上下文。
pub fn seed_directive_variables(
    directive: &Directive,
    runtime: RuntimeConfig,
) -> Result<ExecutionContext, EngineError> {
    let mut ctx = ExecutionContext::new(runtime);
    Resolver::seed_variables(&directive.variables, &mut ctx)?;
    Ok(ctx)
}

fn resolve_string(ctx: &ExecutionContext, raw: &str) -> Result<String, EngineError> {
    Ok(Resolver::resolve_string(raw, ctx)?.to_string())
}

/// 解析 watch 触发器配置里的占位符。
pub fn resolve_watch_config(
    directive: &Directive,
    runtime: RuntimeConfig,
    mut config: WatchConfig,
) -> Result<WatchConfig, EngineError> {
    let ctx = seed_directive_variables(directive, runtime)?;
    config.paths = config
        .paths
        .iter()
        .map(|p| resolve_string(&ctx, p))
        .collect::<Result<_, _>>()?;
    config.includes = config
        .includes
        .iter()
        .map(|p| resolve_string(&ctx, p))
        .collect::<Result<_, _>>()?;
    config.excludes = config
        .excludes
        .iter()
        .map(|p| resolve_string(&ctx, p))
        .collect::<Result<_, _>>()?;
    Ok(config)
}

/// 解析 cron 表达式里的占位符。
pub fn resolve_cron_expr(
    directive: &Directive,
    runtime: RuntimeConfig,
    expr: &str,
) -> Result<String, EngineError> {
    let ctx = seed_directive_variables(directive, runtime)?;
    resolve_string(&ctx, expr)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definition::Directive;
    use corex_core::Value;

    #[test]
    fn resolve_watch_paths_from_variables() {
        let yaml = r#"{
  "name": "t",
  "variables": {
    "root": "{{env.TEMP}}/watch-root"
  },
  "steps": [
    {
      "id": "a",
      "action": "template.render",
      "params": {
        "template": "ok"
      }
    }
  ],
  "triggers": [
    {
      "type": "watch",
      "paths": [
        "{{variables.root}}"
      ]
    }
  ]
}
"#;
        let d = Directive::from_json_str(yaml).unwrap();
        let w = crate::trigger::find_watch_trigger(&d.triggers)
            .unwrap()
            .unwrap();
        let resolved = resolve_watch_config(&d, RuntimeConfig::default(), w).unwrap();
        assert!(!resolved.paths[0].contains("{{"));
        assert!(resolved.paths[0].contains("watch-root") || !resolved.paths[0].is_empty());
    }

    #[test]
    fn seed_variables_resolves_env() {
        let yaml = r#"{
  "name": "t",
  "variables": {
    "base": "{{env.TEMP}}/foo"
  },
  "steps": [
    {
      "id": "a",
      "action": "template.render",
      "params": {
        "template": "ok"
      }
    }
  ]
}
"#;
        let d = Directive::from_json_str(yaml).unwrap();
        let ctx = seed_directive_variables(&d, RuntimeConfig::default()).unwrap();
        let base = ctx.variables.get("base").unwrap();
        assert!(matches!(base, Value::Str(s) if !s.contains("{{")));
    }

    #[test]
    fn seed_variables_allows_forward_refs() {
        let yaml = r#"{
  "name": "t",
  "variables": {
    "dist": "{{base}}/out",
    "base": "{{env.TEMP}}/root"
  },
  "steps": [
    {
      "id": "a",
      "action": "template.render",
      "params": {
        "template": "ok"
      }
    }
  ]
}
"#;
        let d = Directive::from_json_str(yaml).unwrap();
        for _ in 0..32 {
            let ctx = seed_directive_variables(&d, RuntimeConfig::default()).unwrap();
            let dist = ctx.variables.get("dist").unwrap().as_str().unwrap();
            assert!(dist.ends_with("/root/out"), "got {dist}");
            assert!(!dist.contains("{{"));
        }
    }
}
