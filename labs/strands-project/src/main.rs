//! A research agent on the Strands Harness in Rust.
//!
//! Give it a question or topic (and optionally documents to attach). It plans 3-5 sub-questions,
//! gathers evidence with the harness's web and file tools, records every source and claim in a
//! research ledger, checks its citations, streams its work to the terminal and saves:
//!
//! - the Markdown report (`--out`, default `research-report.md`),
//! - the ledger of sub-questions, sources, evidence and flagged claims (`<out>.ledger.json`),
//! - a structured audit of the report (`<out>.audit.json`, skipped with `--no-audit`),
//! - a JSONL log of every tool call and its result status (`<out>.tools.jsonl`).
//!
//!
//! # Langfuse
//!
//! With Langfuse credentials (environment or `.env`), every run is also a Langfuse trace
//! (<https://langfuse.com>, with `langfuse-rust-sdk`), and the prompts are read from Langfuse prompt
//! management, where they are created when they do not exist (see [`prompt`]).
//!
//! The tracing is the Langfuse guide [Integrate Langfuse with Strands](https://langfuse.com/integrations/frameworks/strands-agents)
//! adapted to Rust:
//!
//! | The guide, in Python | Here, in Rust |
//! |---|---|
//! | `pip install "strands-agents[otel]" langfuse` | `strands` with feature `otel`, `langfuse-rust-sdk` with feature `otel` |
//! | `LANGFUSE_*` in `os.environ` | `LANGFUSE_*` from the environment or `.env` ([`prepare_environment`]) |
//! | `get_client()` and `auth_check()` | [`Langfuse::connect`]: `ClientConfig::from_env`, then `LangfuseClient::auth_check` |
//! | The Langfuse client is the OpenTelemetry tracer provider Strands exports through | The `LangfuseTracer`'s provider, registered with `strands::telemetry::setup_tracer`; its `TracerGuard::layer` turns the agent's `tracing` spans into OpenTelemetry spans |
//! | `@observe()` or `start_as_current_observation` with `propagate_attributes` | [`Langfuse::start_run`]: a root observation, with session, user, tags and version on every span of the trace, and the run's model, effort, prompts and documents on the root |
//! | `langfuse.flush()` | [`Langfuse::shutdown`] |
//! | Next steps: manage the prompts in Langfuse | [`Prompts::load`]: the prompts of [`prompt`] are read from Langfuse, and created there when they do not exist |
//! | `LANGFUSE_DEBUG=True` | `LANGFUSE_DEBUG=true`: the SDK's debug log on stderr |
//!
//! One run of the program is one trace:
//!
//! ```text
//! research                                  agent: the topic as input, the report as output
//! ├── invoke_agent research-agent           the research (Strands)
//! │   └── execute_agent_loop_cycle          one per model call and the tool calls it asks for
//! │       ├── chat                          generation: messages, model, token usage, prompt
//! │       └── execute_tool <tool>           tool: arguments and result
//! └── invoke_agent research-agent           the structured audit, unless --no-audit
//! ```
//!
//! The session is the Strands session, so a run resumed with `--session` joins the session of the
//! runs before it.

mod ledger;
mod progress;
mod prompt;

use std::error::Error;
use std::fs::File;
use std::future::Future;
use std::io::{self, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use futures::StreamExt;
use langfuse_rust_sdk::otel::opentelemetry::KeyValue;
use langfuse_rust_sdk::otel::opentelemetry_sdk::Resource;
use langfuse_rust_sdk::otel::opentelemetry_sdk::trace::{Sampler, SdkTracerProvider};
use langfuse_rust_sdk::otel::{
    LangfuseSpanProcessor, LangfuseTracer, Observation, ObservationType, PropagatedAttributes,
    TracingOptions, propagate_attributes,
};
use langfuse_rust_sdk::{ClientConfig, LangfuseClient};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use strands::telemetry::tracing_subscriber::filter::{LevelFilter, Targets};
use strands::telemetry::tracing_subscriber::layer::{Layer, SubscriberExt};
use strands::telemetry::tracing_subscriber::util::SubscriberInitExt;
use strands::telemetry::tracing_subscriber::{fmt, registry};
use strands::telemetry::{TracerConfig, TracerGuard, setup_tracer};
use strands::hooks::AfterToolCallEventData;
use strands::{Agent, AgentResult, AgentStreamEvent, ContentBlock, InvokeOptions};
use strands_harness::{
    BuiltinToolsConfig, Effort, HarnessAgentOptions, McpServersOption, SessionConfig,
    WebSearchSetting, create_harness,
};

use crate::ledger::ResearchLedger;
use crate::progress::Progress;
use crate::prompt::Prompts;

const DEFAULT_MODEL: &str = "bedrock/global.anthropic.claude-sonnet-5-5";
/// The agent's name: its spans are `invoke_agent research-agent`.
const AGENT_NAME: &str = "research-agent";
/// `service.name` of the spans' OpenTelemetry resource; without it they say `unknown_service`.
const SERVICE_NAME: &str = "strands-agent";

type BoxError = Box<dyn Error + Send + Sync>;

const LANGFUSE_PUBLIC_KEY: &str = "LANGFUSE_PUBLIC_KEY";
const LANGFUSE_SECRET_KEY: &str = "LANGFUSE_SECRET_KEY";
const LANGFUSE_BASE_URL: &str = "LANGFUSE_BASE_URL";
const LANGFUSE_DEBUG: &str = "LANGFUSE_DEBUG";
/// The OpenTelemetry conventions Strands follows.
const SEMCONV_OPT_IN: &str = "OTEL_SEMCONV_STABILITY_OPT_IN";
const LATEST_GEN_AI_CONVENTIONS: &str = "gen_ai_latest_experimental";
/// The target of Strands' spans.
const STRANDS_SPANS: &str = "strands::telemetry";
/// The target of the Langfuse SDK's log.
const SDK_LOG: &str = "langfuse_rust_sdk";
/// Name of the root observation and of the trace.
const TRACE_NAME: &str = "research";
/// The tag of the traces.
const TRACE_TAG: &str = "strands-agent";

const USAGE: &str = "\
usage: strands-agent [options] <question or topic>      (or pipe the topic on stdin)

options:
  --doc <path>        attach a document or data file (repeatable)
  --out <path>        where to save the report (default: research-report.md)
  --model <model>     provider/model string (default: $STRANDS_MODEL or a Claude model on Bedrock)
  --effort <level>    reasoning effort: auto, off, minimal, low, medium, high, xhigh, max
  --session <id>      resume (or name) a session stored under .agent/sessions
  --mcp <path>        an mcpServers JSON file whose tools the agent may use as sources
  --exa-search        search the web through Exa (exa.ai, a third party) instead of the
                      provider's search; use it when the default web_search is unavailable
  --no-audit          skip the structured audit after the report
  --user <id>         the user id of the Langfuse trace
  -h, --help          show this help

Langfuse: with LANGFUSE_PUBLIC_KEY and LANGFUSE_SECRET_KEY (environment or .env), each run is a
trace and the prompts are read from Langfuse (the strands-agent/* prompts labelled production,
created from the built-in texts when they do not exist); LANGFUSE_BASE_URL selects the region and
LANGFUSE_DEBUG=true prints the SDK's debug log.";

struct Cli {
    topic: String,
    docs: Vec<PathBuf>,
    out: PathBuf,
    model: String,
    effort: Option<Effort>,
    session: Option<String>,
    mcp: Option<PathBuf>,
    audit: bool,
    exa_search: bool,
    user: Option<String>,
}

fn parse_cli() -> Result<Cli, String> {
    let mut args = std::env::args().skip(1);
    let mut cli = Cli {
        topic: String::new(),
        docs: Vec::new(),
        out: PathBuf::from("research-report.md"),
        model: std::env::var("STRANDS_MODEL").unwrap_or_else(|_| DEFAULT_MODEL.to_string()),
        effort: None,
        session: None,
        mcp: None,
        audit: true,
        exa_search: false,
        user: None,
    };
    let mut words = Vec::new();
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or_else(|| format!("{name} needs a value"));
        match arg.as_str() {
            "-h" | "--help" => return Err(String::new()),
            "--doc" => {
                let path = PathBuf::from(value("--doc")?);
                if !path.exists() {
                    return Err(format!("attached document not found: {}", path.display()));
                }
                cli.docs.push(path.canonicalize().unwrap_or(path));
            }
            "--out" => cli.out = PathBuf::from(value("--out")?),
            "--model" => cli.model = value("--model")?,
            "--effort" => {
                cli.effort = Some(
                    value("--effort")?
                        .parse()
                        .map_err(|e| format!("--effort: {e}"))?,
                )
            }
            "--session" => cli.session = Some(value("--session")?),
            "--mcp" => cli.mcp = Some(PathBuf::from(value("--mcp")?)),
            "--no-audit" => cli.audit = false,
            "--exa-search" => cli.exa_search = true,
            "--user" => cli.user = Some(value("--user")?),
            "--" => words.extend(args.by_ref()),
            flag if flag.starts_with("--") => return Err(format!("unknown option {flag}")),
            word => words.push(word.to_string()),
        }
    }
    cli.topic = if words.is_empty() {
        read_stdin().map_err(|e| e.to_string())?
    } else {
        words.join(" ")
    };
    cli.topic = cli.topic.trim().to_string();
    if cli.topic.is_empty() {
        return Err("no question or topic given".into());
    }
    Ok(cli)
}

fn read_stdin() -> io::Result<String> {
    if io::stdin().is_terminal() {
        eprint!("Research topic or question (end with Ctrl-D): ");
        io::stderr().flush()?;
    }
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    Ok(input)
}

/// How well the sources cover a sub-question.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum Coverage {
    Full,
    Partial,
    None,
}

/// Confidence in an answer.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum Confidence {
    High,
    Medium,
    Low,
}

/// The audit of one sub-question.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct SubQuestionAudit {
    /// The sub-question, as registered.
    question: String,
    /// How well the gathered sources cover it.
    coverage: Coverage,
    /// Confidence in the report's answer to it.
    confidence: Confidence,
    /// Citation ids (such as "S1") of the sources supporting the answer.
    source_ids: Vec<String>,
}

/// A structured audit of the finished research report.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct ResearchAudit {
    /// One entry per sub-question, in report order.
    sub_questions: Vec<SubQuestionAudit>,
    /// Places where sources disagreed, and which side the report found more credible and why.
    conflicts: Vec<String>,
    /// Sub-questions or aspects the sources covered thinly or not at all.
    gaps: Vec<String>,
    /// Claims that rest on the model's own knowledge or only on a secondary source.
    unsupported_claims: Vec<String>,
}

/// The report from the final message: its text blocks only (no reasoning), starting at the title
/// when the model wrote a sentence before it.
fn report_text(result: &AgentResult) -> String {
    let text: Vec<&str> = result
        .last_message()
        .content
        .iter()
        .filter_map(|block| match block {
            ContentBlock::Text(text) => Some(text.text.as_str()),
            _ => None,
        })
        .collect();
    let text = text.join("\n");
    match text.find("\n# ") {
        Some(title) if !text.starts_with("# ") => text[title + 1..].to_string(),
        _ => text,
    }
}

/// Appends one finished tool call and its result status to `<out>.tools.jsonl`. Both phases log
/// through this: the research, as it streams, and the audit.
fn log_tool_call(log: &mut File, done: &AfterToolCallEventData) -> io::Result<()> {
    let line = serde_json::json!({
        "tool": done.tool_use.name,
        "input": done.tool_use.input,
        "status": format!("{:?}", done.result.status),
    });
    writeln!(log, "{line}")
}

fn sibling(out: &Path, suffix: &str) -> PathBuf {
    let stem = out
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("research-report");
    out.with_file_name(format!("{stem}.{suffix}"))
}

fn write_json(path: &Path, value: &impl Serialize) -> io::Result<()> {
    std::fs::write(
        path,
        serde_json::to_string_pretty(value).map_err(io::Error::other)?,
    )
}

fn main() -> strands::Result<()> {
    // Before the runtime starts its threads: this reads `.env` into the environment.
    prepare_environment();
    let cli = match parse_cli() {
        Ok(cli) => cli,
        Err(message) => {
            if !message.is_empty() {
                eprintln!("error: {message}\n");
            }
            eprintln!("{USAGE}");
            std::process::exit(if message.is_empty() { 0 } else { 2 });
        }
    };
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(run(cli))
}

async fn run(cli: Cli) -> strands::Result<()> {
    let langfuse = match Langfuse::connect().await {
        Ok(langfuse) => Some(langfuse),
        Err(reason) => {
            eprintln!("[langfuse] tracing is off: {reason}");
            None
        }
    };

    let prompts = match &langfuse {
        Some(langfuse) => Prompts::load(&langfuse.client).await,
        None => Prompts::built_in("Langfuse is off"),
    };
    if langfuse.is_some() {
        let prompts: Vec<String> = prompts.iter().map(|prompt| prompt.describe()).collect();
        eprintln!("[langfuse] prompts: {}", prompts.join(", "));
    }

    let ledger = Arc::new(ResearchLedger::new(cli.docs.clone()));

    let options = HarnessAgentOptions::builder()
        .model(cli.model.clone())
        .name(AGENT_NAME)
        .instructions(prompts.instructions())
        .maybe_trace_attributes(prompts.link_attributes())
        .tools([ledger.tools()])
        .printer(false)
        .maybe_effort(cli.effort)
        .maybe_session(
            cli.session
                .as_ref()
                .map(|id| SessionConfig::builder().id(id.clone()).build()),
        )
        .maybe_mcp_servers(cli.mcp.clone().map(McpServersOption::from))
        .maybe_builtin_tools(cli.exa_search.then(|| {
            BuiltinToolsConfig::builder()
                .web_search(WebSearchSetting::Exa)
                .build()
        }))
        .build();
    let mut agent = create_harness(options).await?;
    eprintln!("[session {}] model {}", agent.session_id(), cli.model);

    let trace = match &langfuse {
        Some(langfuse) => {
            let session_id = agent.session_id().to_string();
            let trace = langfuse
                .start_run(RunInfo {
                    session_id: &session_id,
                    user_id: cli.user.as_deref(),
                    topic: &cli.topic,
                    model: &cli.model,
                    effort: cli.effort.map(|effort| effort.to_string()),
                    documents: &cli.docs,
                    prompts: &prompts,
                })
                .await;
            eprintln!(
                "[langfuse] project {}, trace {}",
                langfuse.project(),
                trace.url()
            );
            Some(trace)
        }
        None => None,
    };

    let research = research(&cli, &prompts, &mut agent, &ledger);
    let outcome = match &trace {
        Some(trace) => trace.scope(research).await,
        None => research.await,
    };
    if let Some(trace) = &trace {
        trace.finish(&outcome);
    }
    let outcome = match outcome {
        Ok(_) => {
            eprintln!("[resume with --session {}]", agent.session_id());
            agent.shutdown().await
        }
        Err(error) => Err(error),
    };
    if let Some(langfuse) = langfuse {
        langfuse.shutdown().await;
        if let Some(trace) = &trace {
            eprintln!("[langfuse] sent trace {}", trace.url());
        }
    }
    outcome
}

/// Runs the research and the audit, and saves their outputs. Returns the report.
async fn research(
    cli: &Cli,
    prompts: &Prompts,
    agent: &mut Agent,
    ledger: &ResearchLedger,
) -> strands::Result<String> {
    let mut tool_log = File::create(sibling(&cli.out, "tools.jsonl"))?;
    let request = prompts.research_request(&cli.topic, !cli.docs.is_empty());

    let mut report = None;
    let mut progress = Progress::new(agent.tools().iter().map(|tool| tool.name().to_string()));
    {
        let mut stream = agent.stream(request);
        while let Some(event) = stream.next().await {
            match event? {
                AgentStreamEvent::ModelStreamUpdate(update) => {
                    if let Some(text) = update.text_delta() {
                        progress.text(text);
                    }
                }
                AgentStreamEvent::AfterToolCall(done) => {
                    progress.tool_done(&done.tool_use, &done.result);
                    log_tool_call(&mut tool_log, &done)?;
                }
                AgentStreamEvent::AgentResult(result) => {
                    progress.note(&format!("\n[done: {}]", result.stop_reason()));
                    if let Some(metrics) = result.metrics() {
                        let usage = &metrics.accumulated_usage;
                        progress.note(&format!(
                            "[{} cycles, {} input tokens ({} read from cache), {} output tokens]",
                            metrics.cycle_count,
                            usage.total_tokens.saturating_sub(usage.output_tokens),
                            usage.cache_read_input_tokens.unwrap_or(0),
                            usage.output_tokens,
                        ));
                    }
                    report = Some(report_text(&result));
                }
                _ => {}
            }
        }
    }
    progress.finish();

    let report = report.unwrap_or_default();
    std::fs::write(&cli.out, &report)?;
    let ledger_path = sibling(&cli.out, "ledger.json");
    write_json(&ledger_path, &ledger.snapshot())?;
    eprintln!(
        "[saved report to {} and ledger to {}]",
        cli.out.display(),
        ledger_path.display()
    );

    if cli.audit && !report.trim().is_empty() {
        eprintln!("[auditing the report]");
        // Streamed, not `invoke_with`, so that the audit's own tool calls (`review_ledger` and
        // the structured output) reach the tool log as well.
        let mut result = None;
        {
            let mut stream = agent.stream_with(
                prompts.audit_request(),
                InvokeOptions::default().structured_output_schema::<ResearchAudit>(),
            );
            while let Some(event) = stream.next().await {
                match event? {
                    AgentStreamEvent::AfterToolCall(done) => {
                        log_tool_call(&mut tool_log, &done)?;
                    }
                    AgentStreamEvent::AgentResult(audit) => result = Some(audit),
                    _ => {}
                }
            }
        }
        let audit: ResearchAudit = result
            .ok_or_else(|| strands::Error::other("the audit ended without a result"))?
            .structured_output()?;
        let audit_path = sibling(&cli.out, "audit.json");
        write_json(&audit_path, &audit)?;
        for q in &audit.sub_questions {
            eprintln!(
                "  {:?} coverage, {:?} confidence [{}]: {}",
                q.coverage,
                q.confidence,
                q.source_ids.join(", "),
                q.question
            );
        }
        eprintln!(
            "  {} conflicts, {} gaps, {} unsupported claims -> {}",
            audit.conflicts.len(),
            audit.gaps.len(),
            audit.unsupported_claims.len(),
            audit_path.display()
        );
        // The audit's citation check still records evidence and flags claims, so the ledger saved
        // before it is out of date: save it again, over the same file.
        write_json(&ledger_path, &ledger.snapshot())?;
    }

    Ok(report)
}

/// Loads `.env` and sets what Strands reads from the environment when it builds an agent.
///
/// `.env` is the nearest one in the current directory or above it; variables already set keep
/// their value. When Langfuse keys are configured, this also sets, unless they are set already:
///
/// - `LANGFUSE_BASE_URL`, to the URL the SDK resolved (it has a default and reads the older
///   `LANGFUSE_HOST`): Strands records message content as span attributes only when it sees this
///   variable or a Langfuse OTLP endpoint;
/// - `OTEL_SEMCONV_STABILITY_OPT_IN=gen_ai_latest_experimental`: the messages then go into
///   `gen_ai.input.messages` and `gen_ai.output.messages`, and tool calls into
///   `gen_ai.tool.call.arguments` and `gen_ai.tool.call.result`, which Langfuse maps to input and
///   output. With the older conventions they are span events, which Langfuse does not show as
///   input or output.
///
/// It changes the process environment: call it before any other thread exists.
fn prepare_environment() {
    match dotenvy::dotenv() {
        Ok(_) => {}
        Err(error) if error.not_found() => {}
        Err(error) => eprintln!("[langfuse] .env not loaded: {error}"),
    }
    let base_url = ClientConfig::from_env()
        .ok()
        .map(|config| config.base_url().as_str().to_owned());
    for (name, value) in strands_defaults(|name| std::env::var(name).ok(), base_url) {
        // SAFETY: `main` calls this before it starts the Tokio runtime, when the program has no
        // other thread that could read the environment at the same time.
        unsafe { std::env::set_var(name, value) };
    }
}

/// The variables [`prepare_environment`] sets: none without a Langfuse configuration
/// (`base_url` is the SDK's resolved base URL, `None` when the keys are missing).
fn strands_defaults(
    env: impl Fn(&str) -> Option<String>,
    base_url: Option<String>,
) -> Vec<(&'static str, String)> {
    let Some(base_url) = base_url else {
        return Vec::new();
    };
    let is_set = |name: &str| env(name).is_some_and(|value| !value.trim().is_empty());
    let mut defaults = Vec::new();
    if !is_set(LANGFUSE_BASE_URL) {
        defaults.push((LANGFUSE_BASE_URL, base_url.trim_end_matches('/').to_owned()));
    }
    if !is_set(SEMCONV_OPT_IN) {
        defaults.push((SEMCONV_OPT_IN, LATEST_GEN_AI_CONVENTIONS.to_owned()));
    }
    defaults
}

/// The connection to Langfuse of one run of the program.
struct Langfuse {
    client: LangfuseClient,
    tracer: LangfuseTracer,
    /// Strands' registration of the tracer's provider.
    _telemetry: TracerGuard,
    project: String,
}

impl Langfuse {
    /// Connects with the credentials in the environment and checks them, then sends the agent's
    /// spans to Langfuse: registers the tracer's provider with Strands and installs the global
    /// `tracing` subscriber. The error says why the run is not traced.
    async fn connect() -> Result<Self, BoxError> {
        let is_set = |name| std::env::var(name).is_ok_and(|value| !value.trim().is_empty());
        if !is_set(LANGFUSE_PUBLIC_KEY) && !is_set(LANGFUSE_SECRET_KEY) {
            return Err(format!(
                "{LANGFUSE_PUBLIC_KEY} and {LANGFUSE_SECRET_KEY} are not set (environment or .env)"
            )
            .into());
        }
        let client = LangfuseClient::new(ClientConfig::from_env()?)?;
        // Wrong keys must show now: spans are exported in the background, where a rejected export
        // is only a log line.
        let project = client.auth_check().await?;
        // The tracer runs on a provider built here, rather than on the one `client.tracer` builds
        // itself, so that the resource of every span names this program (`service.name`).
        let options = TracingOptions::from_env()?;
        let sample_rate = options.sample_rate;
        let processor = LangfuseSpanProcessor::new(&client, options)?;
        let mut provider = SdkTracerProvider::builder()
            .with_resource(
                Resource::builder()
                    .with_service_name(SERVICE_NAME)
                    .with_attribute(KeyValue::new("service.version", env!("CARGO_PKG_VERSION")))
                    .build(),
            )
            .with_span_processor(processor.clone());
        // The sampler of the options is the provider's job now (environment and release are not:
        // the processor keeps recording them on every observation).
        if sample_rate < 1.0 {
            provider = provider.with_sampler(Sampler::TraceIdRatioBased(sample_rate));
        }
        let tracer = LangfuseTracer::with_provider(&processor, provider.build())?;
        if !tracer.is_enabled() {
            return Err("tracing is disabled in the environment (LANGFUSE_TRACING_ENABLED)".into());
        }

        // Strands exports through the provider it is given; the Langfuse span processor of this
        // provider adds the propagated attributes and keeps the `gen_ai.*` spans.
        let telemetry = setup_tracer(TracerConfig {
            provider: Some(tracer.provider().clone()),
            ..Default::default()
        })?;
        let sdk_log = if is_true(std::env::var(LANGFUSE_DEBUG).ok()) {
            LevelFilter::DEBUG
        } else {
            LevelFilter::WARN
        };
        registry()
            // Strands' spans only: other libraries' `tracing` spans (the AWS SDK's, for example)
            // stay out of the trace.
            .with(
                telemetry
                    .layer()
                    .with_filter(Targets::new().with_target(STRANDS_SPANS, LevelFilter::INFO)),
            )
            // Export failures and dropped spans, which happen in the background.
            .with(
                fmt::layer()
                    .with_writer(std::io::stderr)
                    .with_filter(Targets::new().with_target(SDK_LOG, sdk_log)),
            )
            .try_init()?;

        Ok(Self {
            client,
            tracer,
            _telemetry: telemetry,
            project: project.name,
        })
    }

    /// The name of the Langfuse project of the credentials.
    fn project(&self) -> &str {
        &self.project
    }

    /// Starts the trace of a run: the attributes every span of it gets (trace name, session, tags,
    /// version and user) and, on the root observation, what the run itself was (the topic, the
    /// model, the effort, the prompt versions and the attached documents).
    async fn start_run(&self, run: RunInfo<'_>) -> Run {
        // Only what holds for every span of the trace is propagated. The run's model and effort go
        // on the root observation instead: the agents that tools such as `web_fetch` build run
        // their own (cheaper) model, and a propagated `model` would claim otherwise on their spans.
        let mut attributes = PropagatedAttributes::default()
            .with_trace_name(TRACE_NAME)
            .with_session_id(run.session_id)
            .with_tags([TRACE_TAG])
            .with_version(env!("CARGO_PKG_VERSION"));
        if let Some(user_id) = run.user_id {
            attributes = attributes.with_user_id(user_id);
        }
        // The observation keeps the attributes of the scope it starts in and hands them on to the
        // spans started in its scope (`Run::scope`).
        let root = propagate_attributes(attributes, async {
            self.tracer
                .start_observation(TRACE_NAME, ObservationType::Agent)
        })
        .await;
        root.set_input(run.topic);
        let mut metadata = serde_json::json!({
            "model": run.model,
            "prompts": run.prompts.versions(),
        });
        if let Some(effort) = run.effort {
            metadata["effort"] = serde_json::json!(effort);
        }
        if !run.documents.is_empty() {
            metadata["documents"] = serde_json::json!(run.documents);
        }
        root.set_metadata(&metadata);
        let url = self
            .client
            .trace_url(root.trace_id())
            .await
            .unwrap_or_default();
        Run { root, url }
    }

    /// Exports every span still queued and waits for it. Call it before the program exits.
    async fn shutdown(self) {
        self.tracer.shutdown().await;
    }
}

/// What [`Langfuse::start_run`] records about a run.
struct RunInfo<'a> {
    /// The Strands session, which becomes the Langfuse session.
    session_id: &'a str,
    user_id: Option<&'a str>,
    topic: &'a str,
    model: &'a str,
    effort: Option<String>,
    documents: &'a [PathBuf],
    prompts: &'a Prompts,
}

/// The trace of a run: its root observation.
struct Run {
    root: Observation,
    url: String,
}

impl Run {
    /// Where the Langfuse UI shows the trace (empty if the project could not be resolved).
    fn url(&self) -> &str {
        &self.url
    }

    /// Runs `future` in the trace: the agent invocations it runs become children of the root.
    fn scope<F: Future>(&self, future: F) -> impl Future<Output = F::Output> {
        self.root.in_scope(future)
    }

    /// Ends the trace with the report as output, or the error that ended the run.
    fn finish(&self, outcome: &Result<String, impl std::fmt::Display>) {
        match outcome {
            Ok(report) if !report.trim().is_empty() => {
                self.root.set_output(report);
            }
            Ok(_) => {}
            Err(error) => {
                self.root.record_error(error);
            }
        }
        self.root.end();
    }
}

/// `LANGFUSE_DEBUG` is on: `true` or `1`, in any case.
fn is_true(value: Option<String>) -> bool {
    value.is_some_and(|value| matches!(value.trim().to_ascii_lowercase().as_str(), "true" | "1"))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn defaults(vars: &[(&str, &str)], base_url: Option<&str>) -> Vec<(&'static str, String)> {
        let vars: HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        strands_defaults(|name| vars.get(name).cloned(), base_url.map(str::to_owned))
    }

    #[test]
    fn sets_nothing_without_langfuse() {
        assert!(defaults(&[], None).is_empty());
    }

    #[test]
    fn sets_the_base_url_and_the_latest_conventions() {
        assert_eq!(
            defaults(
                &[(LANGFUSE_BASE_URL, " ")],
                Some("https://cloud.langfuse.com/")
            ),
            vec![
                (LANGFUSE_BASE_URL, "https://cloud.langfuse.com".to_owned()),
                (SEMCONV_OPT_IN, LATEST_GEN_AI_CONVENTIONS.to_owned()),
            ]
        );
    }

    #[test]
    fn keeps_what_is_set() {
        let vars = [
            (LANGFUSE_BASE_URL, "https://us.cloud.langfuse.com"),
            (SEMCONV_OPT_IN, "gen_ai_tool_definitions"),
        ];
        assert!(defaults(&vars, Some("https://us.cloud.langfuse.com/")).is_empty());
    }

    #[test]
    fn reads_the_debug_flag() {
        assert!(is_true(Some("True".into())));
        assert!(is_true(Some("1".into())));
        assert!(!is_true(Some("false".into())));
        assert!(!is_true(None));
    }
}
