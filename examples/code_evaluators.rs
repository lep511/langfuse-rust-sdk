//! Set up a **code evaluator** through the public API: deterministic Python
//! or TypeScript code that Langfuse runs on observations or whole traces and
//! that returns scores, without a judge model. The example follows the
//! "Has answer" evaluator of the Langfuse docs, which handles both scopes:
//!
//! 1. create the evaluator in TypeScript (version 1);
//! 2. attach it to a **disabled** observation rule (production generations)
//!    and a **disabled** trace rule (traces named `support-chat`);
//! 3. replace its code with the Python version of the same function, which
//!    becomes version 2: rules always run the latest version;
//! 4. read the evaluator, its versions and the project's trace rules;
//! 5. list the latest code-evaluator executions, which Langfuse records as
//!    traces in the internal environment `langfuse-code-eval`;
//! 6. ask whether to delete the rules and the evaluator.
//!
//! Code evaluators have no variable mapping: the code reads `ctx`. On an
//! observation rule `ctx.observation` holds the input, output, metadata and
//! tool calls of the matched observation (plus `ctx.experiment` in
//! experiments). On a trace rule `ctx.trace.threads` holds the trace's
//! messages. Each run must return at least one score and finish within
//! 2 seconds, with no network access and no third-party packages.
//!
//! **Writes data**, then asks before cleaning up. In a terminal the example
//! asks whether to delete the rules and the evaluator: Enter or `y` deletes
//! them, `n` keeps them and prints their IDs. Without a terminal (a script,
//! CI) it deletes them without asking. It asks, and deletes, also when a step
//! in between fails. Both rules are created with `enabled: false`, so no code
//! runs on your data, kept or not. To run the evaluator, set
//! `enabled: Some(true)` with `evaluation_rules.update`. An observation rule
//! then scores matching observations as they arrive. A trace rule scores a
//! trace once it has received no observations for a while (10 minutes by
//! default). It only does so for traces written directly through the OTLP
//! endpoint, as the SDK's tracer (feature `otel`) and `ingestion.ingest_traces`
//! do, and the trace needs messages.
//!
//! Langfuse Cloud runs code evaluators. A self-hosted deployment needs a code
//! evaluator dispatcher, and the `aws-lambda` or `external` dispatcher for
//! Python. Without one, creating the evaluator fails and the example prints
//! the API's reason.
//!
//! **Docs:** <https://langfuse.com/docs/evaluation/evaluation-methods/code-evaluators>
//!
//! ```sh
//! LANGFUSE_PUBLIC_KEY=pk-lf-... LANGFUSE_SECRET_KEY=sk-lf-... \
//!   cargo run --example code_evaluators
//! ```

use std::io::{IsTerminal, Write};

use chrono::{Duration, SecondsFormat, Utc};
use langfuse_rust_sdk::api::evaluation_rules::ListEvaluationRulesParams;
use langfuse_rust_sdk::api::observations::ListObservationsParams;
use langfuse_rust_sdk::models::evaluation_common::PublicApiError;
use langfuse_rust_sdk::models::evaluation_rules::{
    CreateEvaluationRuleRequest, EvaluationRuleEvaluatorAssignmentInput, EvaluationRuleFilter,
    EvaluationRuleTarget, OptionsFilterOperator,
};
use langfuse_rust_sdk::models::evaluators::{
    CodeEvaluatorSourceCodeLanguage, CreateEvaluatorRequest, EvaluatorDefinition,
    UpdateCodeEvaluatorRequest, UpdateEvaluatorRequest,
};
use langfuse_rust_sdk::pagination::CursorParams;
use langfuse_rust_sdk::{ClientConfig, LangfuseClient, LangfuseError};

type BoxError = Box<dyn std::error::Error>;

/// Version 1: TypeScript. `ctx.targetType` is `"trace"` on trace rules and
/// `"observation"` on observation rules and in experiments, and only that
/// target's context is set. The runtime strips the types without checking
/// them, so the code may only use erasable syntax (type aliases and
/// annotations, but no enums, namespaces or decorators).
const HAS_ANSWER_TYPESCRIPT: &str = r#"type TraceMessage = {
  role: "system" | "user" | "assistant" | "tool";
  parts: unknown[];
};

type EvaluationContext =
  | { targetType: "trace"; trace: { threads: { messages: TraceMessage[] }[] } }
  | { targetType: "observation"; observation: { output: unknown } };

type EvaluationResult = {
  scores: { name: string; value: boolean; dataType: "BOOLEAN"; comment?: string }[];
};

function evaluate(ctx: EvaluationContext): EvaluationResult {
  const hasAnswer =
    ctx.targetType === "trace"
      ? ctx.trace.threads.some((thread) =>
          thread.messages.some((message) => message.role === "assistant"),
        )
      : ctx.observation.output != null;

  return {
    scores: [
      {
        name: "Has answer",
        value: hasAnswer,
        dataType: "BOOLEAN",
        comment: `Scored one ${ctx.targetType}.`,
      },
    ],
  };
}
"#;

/// Version 2: the same function in Python. `Score` and `EvaluationResult`
/// are defined in the code, as in the template Langfuse starts from. In
/// Python, threads, messages and parts are dictionaries.
const HAS_ANSWER_PYTHON: &str = r#"from dataclasses import dataclass
from typing import Any


@dataclass
class Score:
    value: int | float | str | bool
    name: str
    data_type: str | None = None
    comment: str | None = None
    config_id: str | None = None
    metadata: dict[str, Any] | None = None


@dataclass
class EvaluationResult:
    scores: list[Score]


def evaluate(ctx: Any) -> EvaluationResult:
    """Scores an observation or a trace, depending on the rule that runs it."""
    if ctx.target_type == "trace":
        has_answer = any(
            message["role"] == "assistant"
            for thread in ctx.trace.threads
            for message in thread["messages"]
        )
    else:
        has_answer = ctx.observation.output is not None

    return EvaluationResult(
        scores=[
            Score(
                name="Has answer",
                value=has_answer,
                data_type="BOOLEAN",
                comment=f"Scored one {ctx.target_type}.",
            )
        ]
    )
"#;

fn build_client() -> Result<LangfuseClient, BoxError> {
    Ok(LangfuseClient::new(ClientConfig::from_env()?)?)
}

/// The language of a code evaluator definition, `-` for the other types.
fn language(definition: &EvaluatorDefinition) -> String {
    match definition {
        EvaluatorDefinition::Code {
            source_code_language,
            ..
        } => format!("{source_code_language:?}"),
        _ => "-".into(),
    }
}

/// The reason in an evaluators or evaluation-rules error body, or the error.
fn reason(err: &LangfuseError) -> String {
    PublicApiError::from_error(err)
        .map(|e| e.message)
        .unwrap_or_else(|| err.to_string())
}

/// A `stringOptions` filter: `column` is any of `values`.
fn any_of(column: &str, values: &[&str]) -> EvaluationRuleFilter {
    EvaluationRuleFilter::StringOptions {
        column: column.into(),
        operator: OptionsFilterOperator::AnyOf,
        value: values.iter().map(|v| v.to_string()).collect(),
    }
}

/// A disabled rule that runs one evaluator on `target`. `variable_mapping`
/// is `None`: code evaluators read `ctx` and take no mapping.
fn disabled_rule(
    name: &str,
    target: EvaluationRuleTarget,
    filter: Vec<EvaluationRuleFilter>,
    evaluator_id: &str,
) -> CreateEvaluationRuleRequest {
    CreateEvaluationRuleRequest {
        name: name.into(),
        enabled: false,
        target: Some(target),
        sampling: None,
        filter: Some(filter),
        evaluator_assignments: vec![EvaluationRuleEvaluatorAssignmentInput {
            evaluator_id: evaluator_id.into(),
            variable_mapping: None,
        }],
    }
}

#[tokio::main]
async fn main() -> Result<(), BoxError> {
    let _ = dotenvy::dotenv();
    let client = build_client()?;

    // 1. The evaluator, in TypeScript. Names are not unique: every create
    //    makes a new evaluator at version 1. Keep the code under 256 KB.
    let created = client
        .evaluators
        .create(&CreateEvaluatorRequest::Code {
            name: "rust-sdk-example-has-answer".into(),
            description: Some("Created by the Rust SDK code_evaluators example".into()),
            source_code: HAS_ANSWER_TYPESCRIPT.into(),
            source_code_language: CodeEvaluatorSourceCodeLanguage::Typescript,
        })
        .await;
    let evaluator = match created {
        Ok(evaluator) => evaluator,
        // A deployment without code evaluators (no dispatcher) rejects the
        // request; the error body says why.
        Err(err)
            if err
                .status()
                .is_some_and(|s| (400..500).contains(&s) && s != 401) =>
        {
            println!("Cannot create a code evaluator: {}", reason(&err));
            return Ok(());
        }
        Err(err) => return Err(err.into()),
    };
    println!(
        "Created code evaluator {} v{} ({}, {:?})",
        evaluator.base.name,
        evaluator.base.version,
        language(&evaluator.definition),
        evaluator.base.status
    );

    // Run the rest, then always offer to clean up what was created.
    let mut rule_ids: Vec<String> = Vec::new();
    let outcome = async {
        // 2. Two rules for the same evaluator. The target is fixed at
        //    creation. The observation rule scores each production
        //    generation on its own. The trace rule scores the messages of
        //    each `support-chat` trace once, however many of its
        //    observations match.
        let observation_rule = client
            .evaluation_rules
            .create(&disabled_rule(
                "rust-sdk-example has answer (production generations)",
                EvaluationRuleTarget::Observation,
                vec![
                    any_of("type", &["GENERATION"]),
                    any_of("environment", &["production"]),
                ],
                &evaluator.base.id,
            ))
            .await?;
        rule_ids.push(observation_rule.id.clone());

        // Trace rules accept fewer filter columns (`traceName`, `userId`,
        // `sessionId`, `tags`, `metadata`, …) and no negated operators.
        // Deployments that still write the legacy data model answer 403.
        match client
            .evaluation_rules
            .create(&disabled_rule(
                "rust-sdk-example has answer (support-chat traces)",
                EvaluationRuleTarget::Trace,
                vec![any_of("traceName", &["support-chat"])],
                &evaluator.base.id,
            ))
            .await
        {
            Ok(trace_rule) => rule_ids.push(trace_rule.id.clone()),
            Err(err @ LangfuseError::AccessDenied { .. }) => {
                println!("No trace rule on this deployment: {}", reason(&err));
            }
            Err(err) => return Err(err.into()),
        }
        for id in &rule_ids {
            let rule = client.evaluation_rules.get(id).await?;
            println!(
                "Created rule '{}' (target: {}, enabled: {})",
                rule.name,
                rule.target.as_deref().unwrap_or("-"),
                rule.enabled
            );
        }

        // 3. Replace the code: a new version, here also in another language.
        //    The rules run it from now on, without being updated.
        let updated = client
            .evaluators
            .update(
                &evaluator.base.id,
                &UpdateEvaluatorRequest::Code(UpdateCodeEvaluatorRequest {
                    name: None,
                    description: None,
                    source_code: HAS_ANSWER_PYTHON.into(),
                    source_code_language: CodeEvaluatorSourceCodeLanguage::Python,
                }),
            )
            .await?;
        println!(
            "Replaced the code: v{} ({})",
            updated.base.version,
            language(&updated.definition)
        );

        // 4. The evaluator lists the rules that use it; its versions keep
        //    the earlier code.
        let fetched = client.evaluators.get(&evaluator.base.id).await?;
        println!(
            "Evaluator {} v{} is used by {} rule(s)",
            fetched.base.name,
            fetched.base.version,
            fetched.base.evaluation_rule_assignments.len()
        );
        let versions = client
            .evaluators
            .list_versions(&evaluator.base.id, &CursorParams::default())
            .await?;
        for version in &versions.data {
            println!(
                "  version {}: {}",
                version.base.version,
                language(&version.definition)
            );
        }

        let trace_rules = client
            .evaluation_rules
            .list(&ListEvaluationRulesParams {
                limit: Some(50),
                target: Some("trace".into()),
                ..Default::default()
            })
            .await?;
        println!(
            "Trace rules in the project (first page): {}",
            trace_rules.data.len()
        );

        // 5. Every execution of a code evaluator is recorded as a trace in
        //    the internal environment `langfuse-code-eval`, with the inputs,
        //    the returned scores, logs and errors. The UI hides internal
        //    environments unless you filter on them; the API returns them
        //    when asked.
        let since = (Utc::now() - Duration::days(7)).to_rfc3339_opts(SecondsFormat::Secs, true);
        let executions = client
            .observations
            .list(&ListObservationsParams {
                limit: Some(5),
                environment: Some(vec!["langfuse-code-eval".into()]),
                is_root_observation: Some(true),
                from_start_time: Some(since),
                fields: Some("core,basic".into()),
                ..Default::default()
            })
            .await?;
        if executions.data.is_empty() {
            println!("No code evaluator executions in the last 7 days.");
        } else {
            println!("Latest code evaluator executions:");
            for execution in &executions.data {
                println!(
                    "  {} {} (trace {}, level {})",
                    execution
                        .start_time
                        .to_rfc3339_opts(SecondsFormat::Secs, true),
                    execution.name.as_deref().unwrap_or("-"),
                    execution.trace_id.as_deref().unwrap_or("-"),
                    execution
                        .level
                        .as_ref()
                        .map(|level| format!("{level:?}"))
                        .unwrap_or_else(|| "-".into())
                );
            }
        }
        Ok::<(), BoxError>(())
    }
    .await;

    // 6. Clean up if you agree: the rules first, then the evaluator they
    //    reference. Kept rules stay disabled, so nothing runs.
    let what = format!("the evaluator and its {} rule(s)", rule_ids.len());
    if confirm_delete(&what).await {
        for id in &rule_ids {
            client.evaluation_rules.delete(id).await?;
            println!("Deleted rule {id}");
        }
        client.evaluators.delete(&evaluator.base.id).await?;
        println!("Deleted evaluator {}", evaluator.base.id);
    } else {
        println!("Kept evaluator {}", evaluator.base.id);
        for id in &rule_ids {
            println!("Kept rule {id} (disabled)");
        }
        println!(
            "Delete them in the Langfuse UI (Evaluators), or with \
             `evaluation_rules.delete` and then `evaluators.delete`."
        );
    }

    outcome
}

/// Ask on the terminal whether to delete `what`; Enter or `y` means yes and
/// `n` means no. Without a terminal (a script, CI), or when stdin cannot be
/// read, the answer is yes, so unattended runs leave nothing behind.
async fn confirm_delete(what: &str) -> bool {
    if !std::io::stdin().is_terminal() {
        println!("Not a terminal: deleting {what}.");
        return true;
    }
    print!("Delete {what}? [Y/n] ");
    if std::io::stdout().flush().is_err() {
        return true;
    }
    // Reading stdin blocks, so it runs off the async runtime's threads.
    let answer = tokio::task::spawn_blocking(|| {
        let mut line = String::new();
        std::io::stdin().read_line(&mut line).map(|_| line)
    })
    .await;
    match answer {
        Ok(Ok(line)) => !matches!(line.trim().to_ascii_lowercase().as_str(), "n" | "no"),
        _ => true,
    }
}
