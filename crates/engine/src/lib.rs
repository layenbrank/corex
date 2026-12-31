//! 指令流水线引擎：读 JSON、解析变量、执行步骤。

pub mod audit;
pub mod control_flow;
pub mod cron;
pub mod definition;
pub mod history;
pub mod inputs;
pub mod pipeline;
pub mod resolver;
pub mod run;
#[cfg(feature = "schema")]
pub mod schema;
pub mod starter;
pub mod supervisor;
pub mod system;
pub mod trigger;
pub mod watch;

pub use audit::{AuditEntry, ExecutionAudit};
pub use corex_core::{PermissionKind, PermissionSet};
pub use definition::{
    ActionStep, Condition, Directive, ExpectSpec, InputDecl, OnError, Permissions, RetryPolicy,
    RetrySpec, Step, Trigger, admission, required_permissions, validate_allowed,
    validate_permissions, validate_registered,
};
pub use history::{DirectiveHistory, ExecutionHistory, HistoryEntry, HistorySink};
pub use inputs::{fill_input_defaults, is_input_unset};
pub use pipeline::Pipeline;
pub use resolver::Resolver;
pub use run::{
    DirectiveRunner, DirectiveSource, SupervisorIo, run_directive_json, run_directive_spec,
    run_supervised_directive,
};
pub use supervisor::process::{
    child_supervisor_identity, current_supervisor_identity, is_pid_running, is_supervisor_alive,
    kill_process_tree, spawn_detached,
};
#[cfg(feature = "cron")]
pub use supervisor::supervise_cron_job;
#[cfg(feature = "watch")]
pub use supervisor::supervise_watch_job;
pub use supervisor::{ControlMsg, JobKind, JobMeta, JobView, poll_control, send_control};
pub use supervisor::{ensure_trigger, jobs, send_job, start_detached, stop_job};
pub use trigger::{
    CronConfig, DEBOUNCE_EDGE, DEBOUNCE_MS, Edge, THROTTLE_EDGE, THROTTLE_MS, WatchConfig,
    find_cron_trigger, find_watch_trigger,
};

#[cfg(feature = "cron")]
pub use cron::{
    CronEngine, CronJobSpec, ResolvedCronTz, bind_cron_engine, effective_cron_timezone,
    find_cron_engine, parse_cron_expr, parse_cron_timezone,
};
#[cfg(feature = "watch")]
pub use watch::filter::{WatchFilter, path_matches, watch_relative_path};
#[cfg(feature = "watch")]
pub use watch::{WatchEngine, WatchJobSpec};
