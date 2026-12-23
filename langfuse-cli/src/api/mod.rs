//! `langfuse api`: every operation of the Langfuse public API, one typed clap
//! command per operation (`api <resource> <action>`), plus the `schema` and
//! `versions` built-ins.

use std::path::PathBuf;

use clap::{Args, Subcommand};

use crate::cli::GlobalArgs;
use crate::error::{CliError, Exit, Result};
use crate::operation::{ApiOperation, Context, OperationMeta};
use crate::output::{Format, Io, OutputOptions, write_result};
use crate::{config, execute, paginate, schema};

/// Declare a resource's subcommand enum and its operation list (in
/// declaration order, which is also clap's subcommand order).
macro_rules! resource {
    (
        $(#[$attr:meta])*
        pub enum $name:ident {
            $( $(#[$vattr:meta])* $variant:ident($ty:ty), )+
        }
    ) => {
        $(#[$attr])*
        #[derive(Debug, clap::Subcommand)]
        // Parsed once per run; boxing the actions would buy nothing.
        #[allow(clippy::large_enum_variant)]
        pub enum $name {
            $( $(#[$vattr])* $variant($ty), )+
        }

        impl $name {
            /// The selected action.
            pub fn operation(&self) -> &dyn $crate::operation::ApiOperation {
                match self {
                    $( Self::$variant(operation) => operation, )+
                }
            }

            /// Every action's operation, in declaration order.
            pub fn metas() -> Vec<&'static $crate::operation::OperationMeta> {
                vec![ $( &<$ty as $crate::operation::Operation>::META, )+ ]
            }
        }

        // Evaluate every `META` when the crate is checked, not only when it
        // is built: its `const fn` builder asserts what the executor needs.
        const _: () = {
            $( let _ = <$ty as $crate::operation::Operation>::META; )+
        };
    };
}

/// An operation whose inputs are string path parameters only.
macro_rules! path_op {
    (
        $name:ident { $( $(#[$fattr:meta])* $field:ident => $wire:literal ),* $(,)? }
        meta = $meta:expr;
    ) => {
        #[derive(Debug, clap::Args)]
        pub struct $name {
            $( $(#[$fattr])* $field: String, )*
        }

        impl $crate::operation::Operation for $name {
            const META: $crate::operation::OperationMeta = $meta;

            fn prepare(
                &self,
                _ctx: &mut $crate::operation::Context<'_>,
            ) -> $crate::error::Result<$crate::operation::PreparedRequest> {
                Ok($crate::operation::PreparedRequest::new(&Self::META)
                    $( .path_param($wire, &self.$field) )*)
            }
        }

        // The parameters filled above exist in the path: checked when compiled.
        const _: () = {
            $( assert!(
                <$name as $crate::operation::Operation>::META.has_path_parameter($wire),
                concat!("the path of ", stringify!($name), " has no parameter ", $wire)
            ); )*
        };
    };
}

/// An operation with string path parameters and a body given only through
/// `--body-json` / `--body-file`.
macro_rules! json_op {
    (
        $name:ident { $( $(#[$fattr:meta])* $field:ident => $wire:literal ),* $(,)? }
        meta = $meta:expr;
    ) => {
        #[derive(Debug, clap::Args)]
        pub struct $name {
            $( $(#[$fattr])* $field: String, )*
            #[command(flatten)]
            body: $crate::args::JsonBody,
        }

        impl $crate::operation::Operation for $name {
            const META: $crate::operation::OperationMeta = $meta.json_only();

            fn prepare(
                &self,
                ctx: &mut $crate::operation::Context<'_>,
            ) -> $crate::error::Result<$crate::operation::PreparedRequest> {
                Ok($crate::operation::PreparedRequest::new(&Self::META)
                    $( .path_param($wire, &self.$field) )*
                    .body(self.body.read(ctx)?))
            }
        }

        // The parameters filled above exist in the path: checked when compiled.
        const _: () = {
            $( assert!(
                <$name as $crate::operation::Operation>::META.has_path_parameter($wire),
                concat!("the path of ", stringify!($name), " has no parameter ", $wire)
            ); )*
        };
    };
}

/// A list with string path parameters and `--page` / `--limit` only.
macro_rules! page_list_op {
    (
        $name:ident { $( $(#[$fattr:meta])* $field:ident => $wire:literal ),* $(,)? }
        meta = $meta:expr;
    ) => {
        #[derive(Debug, clap::Args)]
        pub struct $name {
            $( $(#[$fattr])* $field: String, )*
            #[command(flatten)]
            page: $crate::args::PageArgs,
            #[command(flatten)]
            all: $crate::args::AllPages,
        }

        impl $crate::operation::Operation for $name {
            const META: $crate::operation::OperationMeta = $meta.page();

            fn prepare(
                &self,
                _ctx: &mut $crate::operation::Context<'_>,
            ) -> $crate::error::Result<$crate::operation::PreparedRequest> {
                $crate::operation::PreparedRequest::new(&Self::META)
                    $( .path_param($wire, &self.$field) )*
                    .query(&self.page.params())
            }

            fn all_pages(&self) -> Option<&$crate::args::AllPages> {
                Some(&self.all)
            }
        }

        // The parameters filled above exist in the path: checked when compiled.
        const _: () = {
            $( assert!(
                <$name as $crate::operation::Operation>::META.has_path_parameter($wire),
                concat!("the path of ", stringify!($name), " has no parameter ", $wire)
            ); )*
        };
    };
}

/// A list with string path parameters and `--cursor` / `--limit` only.
macro_rules! cursor_list_op {
    (
        $name:ident { $( $(#[$fattr:meta])* $field:ident => $wire:literal ),* $(,)? }
        meta = $meta:expr;
    ) => {
        #[derive(Debug, clap::Args)]
        pub struct $name {
            $( $(#[$fattr])* $field: String, )*
            #[command(flatten)]
            cursor: $crate::args::CursorArgs,
            #[command(flatten)]
            all: $crate::args::AllPages,
        }

        impl $crate::operation::Operation for $name {
            const META: $crate::operation::OperationMeta = $meta.cursor();

            fn prepare(
                &self,
                _ctx: &mut $crate::operation::Context<'_>,
            ) -> $crate::error::Result<$crate::operation::PreparedRequest> {
                $crate::operation::PreparedRequest::new(&Self::META)
                    $( .path_param($wire, &self.$field) )*
                    .query(&self.cursor.params())
            }

            fn all_pages(&self) -> Option<&$crate::args::AllPages> {
                Some(&self.all)
            }
        }

        // The parameters filled above exist in the path: checked when compiled.
        const _: () = {
            $( assert!(
                <$name as $crate::operation::Operation>::META.has_path_parameter($wire),
                concat!("the path of ", stringify!($name), " has no parameter ", $wire)
            ); )*
        };
    };
}

/// Declare the `Resource` enum: the stable resources, then the unstable ones
/// (behind the `unstable` feature).
macro_rules! resources {
    (
        stable { $( $(#[$attr:meta])* $variant:ident($ty:ty), )+ }
        unstable { $( $(#[$uattr:meta])* $uvariant:ident($uty:ty), )* }
    ) => {
        /// A resource of the API.
        #[derive(Debug, Subcommand)]
        #[allow(clippy::large_enum_variant)]
        pub enum Resource {
            $(
                $(#[$attr])*
                #[command(subcommand, arg_required_else_help = true)]
                $variant($ty),
            )+
            $(
                #[cfg(feature = "unstable")]
                $(#[$uattr])*
                #[command(subcommand, arg_required_else_help = true)]
                $uvariant($uty),
            )*
        }

        impl Resource {
            /// The selected action.
            pub fn operation(&self) -> &dyn ApiOperation {
                match self {
                    $( Self::$variant(command) => command.operation(), )+
                    $( #[cfg(feature = "unstable")] Self::$uvariant(command) => command.operation(), )*
                }
            }

            /// The operations of every resource, in declaration order.
            pub fn metas() -> Vec<Vec<&'static OperationMeta>> {
                #[allow(unused_mut)]
                let mut out = vec![ $( <$ty>::metas(), )+ ];
                $( #[cfg(feature = "unstable")] out.push(<$uty>::metas()); )*
                out
            }
        }
    };
}

pub mod annotation_queues;
pub mod audit_log_export;
pub mod comments;
pub mod dataset_items;
pub mod datasets;
pub mod evaluation_rules;
pub mod evaluators;
pub mod experiments;
pub mod feedback;
pub mod health;
pub mod integrations;
pub mod llm_connections;
pub mod media;
pub mod metrics;
pub mod models;
pub mod observations;
pub mod organization_models;
pub mod organizations;
pub mod otel;
pub mod projects;
pub mod prompts;
pub mod scim;
pub mod score_configs;
pub mod scores;
pub mod skills;
pub mod traces;
#[cfg(feature = "unstable")]
pub mod unstable_billable_units;
#[cfg(feature = "unstable")]
pub mod unstable_dashboard_widgets;
#[cfg(feature = "unstable")]
pub mod unstable_dashboards;
#[cfg(feature = "unstable")]
pub mod unstable_topics;

resources! {
    stable {
        /// Annotation queues, their items and assignments
        AnnotationQueues(annotation_queues::Command),
        /// Alias of the audit log export actions of `organizations`
        #[command(name = "audit-log-export", hide = true)]
        AuditLogExport(audit_log_export::AliasCommand),
        /// Comments on traces, observations, sessions and prompts
        Comments(comments::Command),
        /// Items of datasets
        DatasetItems(dataset_items::Command),
        /// Datasets
        #[command(alias = "datasets-v2")]
        Datasets(datasets::Command),
        /// Evaluation rules: which observations evaluators score
        #[command(alias = "evaluation-rules-v2")]
        EvaluationRules(evaluation_rules::Command),
        /// Evaluators: LLM-as-a-judge prompts and code that produce scores
        #[command(alias = "evaluators-v2")]
        Evaluators(evaluators::Command),
        /// Items of experiments (dataset runs)
        ExperimentItems(experiments::ItemsCommand),
        /// Experiments (dataset runs)
        Experiments(experiments::Command),
        /// Feedback about Langfuse itself
        Feedback(feedback::Command),
        /// Check the health of the API and its database (no credentials needed)
        Health(health::Command),
        /// Blob storage integrations (organization-scoped key)
        #[command(alias = "blob-storage-integrations")]
        Integrations(integrations::Command),
        /// LLM connections used by the playground and evaluators
        LlmConnections(llm_connections::Command),
        /// Media records (images, audio, files) and their uploads
        Media(media::Command),
        /// Metrics queries (v2)
        #[command(alias = "metrics-v2")]
        Metrics(metrics::Command),
        /// Model definitions and prices
        Models(models::Command),
        /// Observations: spans, generations, events and the other observation types
        #[command(alias = "observations-v2")]
        Observations(observations::Command),
        /// The organization of an organization-scoped key: memberships, projects, API keys, LLM
        /// connections, model definitions, audit log export
        Organizations(organizations::Command),
        /// Alias of the model actions of `organizations`
        #[command(name = "organization-models", hide = true)]
        OrganizationModels(organization_models::AliasCommand),
        /// OpenTelemetry (OTLP/HTTP) trace ingestion
        #[command(alias = "otel-v1", alias = "opentelemetry")]
        Otel(otel::Command),
        /// Projects, their API keys and memberships
        Projects(projects::Command),
        /// Prompts and their versions
        Prompts(prompts::Command),
        /// The deprecated v2 prompt list, and aliases of the other `prompts` actions
        #[command(name = "prompts-v2")]
        PromptsV2(prompts::V2Command),
        /// Alias of `prompts list`
        #[command(name = "prompts-v3", hide = true)]
        PromptsV3(prompts::V3Alias),
        /// Alias of `prompts update-version`
        #[command(name = "prompt-version", hide = true)]
        PromptVersion(prompts::VersionAlias),
        /// SCIM user and group provisioning (organization-scoped key)
        Scim(scim::Command),
        /// Score configs: the schemas of scores
        ScoreConfigs(score_configs::Command),
        /// Scores of traces, observations, sessions and experiments
        Scores(scores::Command),
        /// Alias of `scores list`
        #[command(name = "scores-v3", hide = true)]
        ScoresV3(scores::V3Alias),
        /// Agent skills: versions, labels, tags and files (see also `langfuse skills`)
        Skills(skills::Command),
        /// Delete traces (reading traces is deprecated: use `observations`)
        ///
        /// Langfuse v4 is observations-first. The trace read endpoints, GET /api/public/traces and
        /// GET /api/public/traces/{traceId}, are deprecated and no longer in the API spec, and
        /// Langfuse Cloud stops serving them on 2026-11-16. Read traces through the Observations
        /// API v2 (`langfuse api observations list`), which returns observations with their
        /// traceId. Deleting traces is still supported.
        #[command(alias = "trace", after_help = TRACES_AFTER_HELP)]
        Traces(traces::Command),
    }
    unstable {
        /// Alias of `unstable-organizations list-billable-units`
        #[command(name = "unstable-billable-units", hide = true)]
        UnstableBillableUnits(unstable_billable_units::AliasCommand),
        /// Dashboard widgets: standalone chart definitions (unstable API)
        UnstableDashboardWidgets(unstable_dashboard_widgets::Command),
        /// Dashboards and their placements (unstable API)
        UnstableDashboards(unstable_dashboards::Command),
        /// Organization billable units (unstable API, organization-scoped key)
        UnstableOrganizations(unstable_billable_units::Command),
        /// Topics: assignments of traces to topics (unstable API, public beta)
        UnstableTopicAssignments(unstable_topics::AssignmentsCommand),
        /// Topics: facets (unstable API, public beta)
        UnstableTopicFacets(unstable_topics::FacetsCommand),
        /// Topics: previews of topic maps (unstable API, public beta)
        UnstableTopicMapPreviews(unstable_topics::PreviewsCommand),
        /// Topics: topic maps, live and snapshots (unstable API, public beta)
        UnstableTopicMaps(unstable_topics::MapsCommand),
        /// Topics: per-trace summaries (unstable API, public beta)
        UnstableTopicSummaries(unstable_topics::SummariesCommand),
        /// Topics: the topics of the topic maps (unstable API, public beta)
        UnstableTopics(unstable_topics::TopicsCommand),
    }
}

const TRACES_AFTER_HELP: &str = "\
Instead of the deprecated trace reads (Observations API v2):
  # One trace: its observations, with the trace name, tags and release
  langfuse api observations list --trace-id <TRACE_ID> --from-start-time <DATE> \\
    --fields core,basic,trace_context,io --all
  # A list of traces: the root observations, about one per trace
  langfuse api observations list --is-root-observation --from-start-time <DATE> \\
    --fields core,basic,trace_context --format table --columns traceId,traceName,startTime
  # Trace counts and costs: the Metrics API v2
  langfuse api metrics get --help

Migration guide: https://langfuse.com/faq/all/deprecated-api-migration#traces";

const API_AFTER_HELP: &str = "\
Discovery:
  langfuse api help [resource] [action]   Help of a resource or action (also: api <resource> <action> help)
  langfuse api schema --json              Machine-readable command schema
  langfuse api versions                   The API spec this CLI targets; `versions detect` asks the server

OpenAPI tags and route versions also work as resource names (scores-v3 list, prompts-v2 get, …).";

/// `langfuse api`.
#[derive(Debug, Args)]
#[command(
    arg_required_else_help = true,
    subcommand_value_name = "RESOURCE",
    subcommand_help_heading = "Resources",
    after_help = API_AFTER_HELP
)]
pub struct ApiArgs {
    #[command(flatten)]
    pub output: ApiOutputArgs,

    #[command(subcommand)]
    pub command: ApiCommand,
}

/// Output options of `langfuse api`, accepted after any of its subcommands.
#[derive(Debug, Clone, Default, Args)]
#[command(next_help_heading = "Output options")]
pub struct ApiOutputArgs {
    /// Print the request as a curl command instead of sending it
    #[arg(long, global = true)]
    pub curl: bool,

    /// Show the credentials in --curl output
    #[arg(long, global = true)]
    pub show_secrets: bool,

    /// Write the response body to a file instead of stdout
    #[arg(long, global = true, value_name = "PATH")]
    pub output: Option<PathBuf>,

    /// Output format of the response
    #[arg(long, global = true, value_enum, default_value_t)]
    pub format: Format,

    /// Table columns, comma-separated dotted paths (usage.total), with --format table
    #[arg(long, global = true, value_delimiter = ',', value_name = "COLUMNS")]
    pub columns: Vec<String>,
}

/// Subcommands of `langfuse api`.
#[derive(Debug, Subcommand)]
#[allow(clippy::large_enum_variant)]
pub enum ApiCommand {
    #[command(flatten)]
    Resource(Resource),

    /// Machine-readable schema of every command (with --json)
    #[command(alias = "__schema", alias = "__spec")]
    Schema,

    /// The API version this CLI targets
    Versions {
        #[command(subcommand)]
        action: Option<VersionsAction>,
    },
}

/// `langfuse api versions …`.
#[derive(Debug, Subcommand)]
pub enum VersionsAction {
    /// Print the API spec this CLI targets (the default)
    List,
    /// Ask the server for its version (GET /api/public/health)
    Detect,
}

/// The API spec this CLI implements.
pub const SPEC: &str = "OpenAPI spec of 2026-12-23 (Langfuse Cloud), via langfuse-rust-sdk";

/// Run `langfuse api …`.
pub async fn run(api: &ApiArgs, globals: &GlobalArgs, io: &mut Io<'_>) -> Result<Exit> {
    match &api.command {
        ApiCommand::Schema => {
            if globals.json {
                let schema = schema::schema();
                io.out_with(|out| {
                    serde_json::to_writer(&mut *out, &schema)?;
                    out.write_all(b"\n")
                })?;
            } else {
                let help = crate::command()
                    .find_subcommand_mut("api")
                    .map(|api| api.render_help());
                if let Some(help) = help {
                    let text = if io.color_stdout(globals.color) {
                        help.ansi().to_string()
                    } else {
                        help.to_string()
                    };
                    io.out(text.as_bytes())?;
                }
                io.out(b"\nPass --json for the machine-readable schema.\n")?;
            }
            Ok(Exit::Success)
        }
        ApiCommand::Versions { action } => match action {
            None | Some(VersionsAction::List) => {
                io.out(format!("{SPEC} {}\n", execute::SDK_VERSION).as_bytes())?;
                Ok(Exit::Success)
            }
            Some(VersionsAction::Detect) => {
                let settings = config::load(globals)?;
                let client = settings.client()?;
                let health = client.health.check().await?;
                io.out(format!("{}\n", health.version).as_bytes())?;
                Ok(Exit::Success)
            }
        },
        ApiCommand::Resource(resource) => call(resource.operation(), api, globals, io).await,
    }
}

async fn call(
    operation: &dyn ApiOperation,
    api: &ApiArgs,
    globals: &GlobalArgs,
    io: &mut Io<'_>,
) -> Result<Exit> {
    let meta = operation.meta();
    let output = &api.output;
    let all = operation.all_pages().filter(|all| all.all);
    if all.is_some() && output.curl {
        return Err(CliError::usage("--all cannot be combined with --curl"));
    }
    if !output.columns.is_empty() && output.format != Format::Table {
        return Err(CliError::usage("--columns requires --format table"));
    }

    let request = {
        let mut ctx = Context {
            stdin: &mut *io.stdin,
        };
        operation.prepare(&mut ctx)?
    };
    // A brace in a prepared path is a parameter the operation did not fill
    // (values are percent-encoded, so they never contain one).
    if request.path.contains('{') {
        return Err(CliError::new(
            Exit::Internal,
            format!(
                "{}: a path parameter is unfilled in {}",
                meta.operation_id, request.path
            ),
        ));
    }
    let settings = config::load(globals)?;
    if meta.auth {
        settings.require_credentials()?;
    }
    if output.curl {
        let curl = execute::render_curl(&settings, &request, output.show_secrets)?;
        io.out(format!("{curl}\n").as_bytes())?;
        return Ok(Exit::Success);
    }

    let http = settings.http_client()?;
    let stream = output.format == Format::Ndjson && output.output.is_none() && !globals.json;
    let result = match (all, meta.pagination) {
        (Some(all), Some(pagination)) => {
            let max_items = all.max_items.unwrap_or(crate::args::DEFAULT_MAX_ITEMS);
            paginate::all_pages(&http, &settings, request, pagination, max_items, stream, io)
                .await?
        }
        _ => execute::execute(&http, &settings, &request).await?,
    };
    let columns = if output.columns.is_empty() {
        meta.columns
            .iter()
            .map(|column| (*column).to_owned())
            .collect()
    } else {
        output.columns.clone()
    };
    let options = OutputOptions {
        envelope: globals.json,
        file: output.output.clone(),
        format: output.format,
        columns,
        color: io.color_stdout(globals.color),
        width: io.width,
    };
    write_result(&result, &options, io)
}
