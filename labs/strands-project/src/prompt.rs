//! The research agent's prompts: every text the program sends to the model.
//!
//! With Langfuse they are read from its prompt management, the version labelled `production`, and
//! a prompt that does not exist there yet is created from its built-in text below
//! ([`Prompts::load`]). Without Langfuse, or when a prompt cannot be read or is not usable, the
//! program uses the built-in text. Changing a built-in text below therefore changes nothing for a
//! prompt that already exists in Langfuse: publish a new `production` version of it there.
//!
//! | Langfuse prompt | Built-in text | Variables | Sent as |
//! |---|---|---|---|
//! | `strands-agent/instructions` | [`RESEARCH_METHOD`] and [`TOOL_PROTOCOL`] | | the agent's instructions, appended to the Strands Harness system prompt |
//! | `strands-agent/research-request` | [`RESEARCH_REQUEST`] | `topic` | the research request |
//! | `strands-agent/attached-documents` | [`ATTACHED_DOCUMENTS`] | | added to the request when documents are attached |
//! | `strands-agent/audit-request` | [`AUDIT_REQUEST`] | | the request for the structured audit |
//!
//! The research agent's `chat` generations are linked to the version of
//! `strands-agent/instructions` they run with ([`Prompts::link_attributes`]); those of `web_fetch`'s
//! own model calls, which have another system prompt, are not.
//!
//! The tool descriptions (`ledger.rs`) and the audit schema (`main.rs`) stay in the code: they are
//! the tools' interface, not prompts.

use std::collections::BTreeMap;
use std::sync::Arc;

use futures::future::join_all;
use langfuse_rust_sdk::api::prompts::{GetPromptOptions, ListPromptsV3Params};
use langfuse_rust_sdk::models::prompts::{BasePrompt, CreatePromptRequest, Prompt};
use langfuse_rust_sdk::otel::attributes::{OBSERVATION_PROMPT_NAME, OBSERVATION_PROMPT_VERSION};
use langfuse_rust_sdk::{LangfuseClient, LangfuseError};
use serde_json::{Value, json};
use strands::telemetry::AttributeValue;

/// The label of the prompt versions the program reads, and gives the versions it creates.
const PROMPT_LABEL: &str = "production";
/// The tag of the prompts the program creates.
const PROMPT_TAG: &str = "strands-agent";

/// The research method, as given by the user.
pub const RESEARCH_METHOD: &str = r#"You are a research agent. Given a question or topic:

1. Break it into 3-5 concrete sub-questions that, answered together, cover the topic.
2. For each sub-question, gather evidence from the sources available to you: documents and data attached to the session, and any search or fetch tools you've been given. Prefer primary sources, official docs, and peer-reviewed work over blog posts and summaries.
3. Read the sources in full. Don't skim. Extract specific claims, data points, and direct quotes with attribution.
4. Write a report that answers the original question. Structure it by sub-question, cite every non-obvious claim inline, and close with a "Confidence and gaps" section noting where sources disagreed or where coverage was thin.
5. Before you send the report, check every citation. Where a citation points to a secondary source and you can reach the primary one, cite the primary source instead. Flag any claim where no stronger source was available.

Be skeptical. If sources conflict, say so and explain which you find more credible and why. If the available sources don't cover a sub-question, say so instead of answering from memory, and clearly label anything that comes from your own knowledge rather than a source."#;

/// How the method maps onto this program's tools and outputs.
pub const TOOL_PROTOCOL: &str = r#"## How to work in this session

- Start with `list_attached_documents`. Attached documents are sources too: read each one in full with `read`.
- Step 1: call `register_sub_questions` with your 3-5 sub-questions before gathering any evidence.
- Step 2-3: use `web_search` to find candidate sources and `web_fetch` (or `read` for local files) to read them. When you fetch a page, ask for the full relevant content, specific numbers and verbatim quotes, not a summary. Use `programmatic_tool_caller` to fetch several pages in parallel when that helps.
  - Call `record_source` for every source you actually use, with an honest `kind` and `read_in_full`. Cite it in the report by the id it returns, such as [S3].
  - Call `record_evidence` for each specific claim, data point or quote, linked to its sub-question and source. A source you cite with no evidence recorded counts as not used.
- Step 5, before you write the report: call `review_ledger` and work through every item under "Citation check". Where the review reports a sub-question or a source without evidence, call `record_evidence` for what you did take from the sources; only say that the sources don't cover a sub-question when they really don't. Look for the primary source behind each secondary one; when you find it, record it with `primary_for` set to the secondary source's id and cite it instead. Call `flag_claim` for each claim that still rests only on a secondary source, and for each statement that comes from your own knowledge. Call `review_ledger` again, and keep going until every problem is either fixed or covered by a flag. Do not write the report before this check.
- Do not write the report to a file: this program saves it for you.

## Report format

Your final message must be the complete report in Markdown and nothing else (no preamble). Use this structure:

# <title>
A short direct answer to the original question.
## Q1: <sub-question>  (one section per sub-question, with inline citations like [S1] or [S1, S4])
## Confidence and gaps
Where sources disagreed and which you found more credible and why, sub-questions with thin or no coverage, and every flagged claim. Label claims from your own knowledge as "(own knowledge, not sourced)".
## Sources
One line per cited source: [S1] Title. Kind. URL or path."#;

/// The research request; `{{topic}}` is the question or topic.
pub const RESEARCH_REQUEST: &str =
    "Research the following question or topic and produce the report:\n\n{{topic}}";

/// Added to the research request, after a blank line, when documents are attached.
pub const ATTACHED_DOCUMENTS: &str =
    "Documents are attached to this session; call `list_attached_documents`.";

/// The follow-up request for the structured audit of the report.
pub const AUDIT_REQUEST: &str = "Audit the report you just wrote against the research ledger (call `review_ledger` first). \
Fill in the schema honestly: for each sub-question give its coverage, your confidence, and the source ids that support it; \
list where sources conflicted, the remaining gaps, and every claim that rests on your own knowledge or only on a secondary source.";

/// One of the program's prompts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptId {
    Instructions,
    ResearchRequest,
    AttachedDocuments,
    AuditRequest,
}

impl PromptId {
    pub const ALL: [Self; 4] = [
        Self::Instructions,
        Self::ResearchRequest,
        Self::AttachedDocuments,
        Self::AuditRequest,
    ];

    /// Its name in Langfuse, in the `strands-agent` folder.
    pub fn name(self) -> &'static str {
        match self {
            Self::Instructions => "strands-agent/instructions",
            Self::ResearchRequest => "strands-agent/research-request",
            Self::AttachedDocuments => "strands-agent/attached-documents",
            Self::AuditRequest => "strands-agent/audit-request",
        }
    }

    /// The built-in text: the first version of the prompt in Langfuse, and the text used without it.
    pub fn built_in_text(self) -> String {
        match self {
            Self::Instructions => format!("{RESEARCH_METHOD}\n\n{TOOL_PROTOCOL}"),
            Self::ResearchRequest => RESEARCH_REQUEST.to_owned(),
            Self::AttachedDocuments => ATTACHED_DOCUMENTS.to_owned(),
            Self::AuditRequest => AUDIT_REQUEST.to_owned(),
        }
    }

    /// The variables its text must use.
    fn required_variables(self) -> &'static [&'static str] {
        match self {
            Self::ResearchRequest => &["topic"],
            _ => &[],
        }
    }

    /// Why a version of the prompt read from Langfuse cannot be used, if it cannot.
    pub fn check(self, prompt: &Prompt) -> Result<(), String> {
        let Prompt::Text { .. } = prompt else {
            return Err("is a chat prompt; the program needs a text prompt".to_owned());
        };
        let variables = prompt.variables();
        let missing: Vec<String> = self
            .required_variables()
            .iter()
            .filter(|name| !variables.iter().any(|variable| variable == *name))
            .map(|name| format!("{{{{{name}}}}}"))
            .collect();
        if missing.is_empty() {
            Ok(())
        } else {
            Err(format!("does not use {}", missing.join(", ")))
        }
    }
}

/// Where the text of a prompt comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// The version labelled `production` in Langfuse.
    Langfuse,
    /// The version the program has just created in Langfuse from the built-in text.
    Created,
    /// The built-in text, for this reason.
    BuiltIn(String),
}

/// A prompt ready to use.
#[derive(Debug, Clone)]
pub struct LoadedPrompt {
    pub id: PromptId,
    pub prompt: Arc<Prompt>,
    pub origin: Origin,
}

impl LoadedPrompt {
    /// The built-in text of `id`, used for `reason`.
    pub fn built_in(id: PromptId, reason: impl Into<String>) -> Self {
        let base = BasePrompt {
            name: id.name().to_owned(),
            is_fallback: true,
            ..Default::default()
        };
        let prompt = Arc::new(Prompt::Text {
            base,
            prompt: id.built_in_text(),
        });
        Self {
            id,
            prompt,
            origin: Origin::BuiltIn(reason.into()),
        }
    }

    /// Its version in Langfuse; `None` for the built-in text.
    pub fn version(&self) -> Option<i64> {
        match self.origin {
            Origin::BuiltIn(_) => None,
            Origin::Langfuse | Origin::Created => Some(self.prompt.version()),
        }
    }

    /// `strands-agent/instructions v3`, `... v1 (created)` or `... (built-in: <reason>)`.
    pub fn describe(&self) -> String {
        match (&self.origin, self.version()) {
            (Origin::BuiltIn(reason), _) => format!("{} (built-in: {reason})", self.id.name()),
            (Origin::Created, Some(version)) => format!("{} v{version} (created)", self.id.name()),
            (_, Some(version)) => format!("{} v{version}", self.id.name()),
            (_, None) => self.id.name().to_owned(),
        }
    }

    /// The text with `variables` (a JSON object) filled in.
    fn text(&self, variables: &Value) -> String {
        self.prompt
            .compile(variables)
            .ok()
            .and_then(|compiled| compiled.into_text())
            .unwrap_or_else(|| self.id.built_in_text())
    }
}

/// The prompts of a run.
#[derive(Debug, Clone)]
pub struct Prompts {
    prompts: Vec<LoadedPrompt>,
}

impl Prompts {
    /// One loaded prompt per [`PromptId`]; any missing one uses its built-in text.
    pub fn new(mut loaded: Vec<LoadedPrompt>) -> Self {
        for id in PromptId::ALL {
            if !loaded.iter().any(|prompt| prompt.id == id) {
                loaded.push(LoadedPrompt::built_in(id, "not loaded"));
            }
        }
        Self { prompts: loaded }
    }

    /// Reads the program's prompts from Langfuse, the versions labelled `production`.
    ///
    /// A prompt that does not exist in Langfuse is created from its built-in text, labelled
    /// `production` and tagged `strands-agent`. A prompt that exists without a `production` version
    /// is left as it is. Each prompt that cannot be read or created, or that is not usable (see
    /// [`PromptId::check`]), is replaced by its built-in text, with the reason.
    pub async fn load(client: &LangfuseClient) -> Self {
        Self::new(join_all(PromptId::ALL.map(|id| load_prompt(client, id))).await)
    }

    /// Every prompt with its built-in text, for `reason`.
    pub fn built_in(reason: &str) -> Self {
        Self::new(
            PromptId::ALL
                .into_iter()
                .map(|id| LoadedPrompt::built_in(id, reason))
                .collect(),
        )
    }

    pub fn get(&self, id: PromptId) -> &LoadedPrompt {
        self.prompts
            .iter()
            .find(|prompt| prompt.id == id)
            .expect("Prompts::new fills in every prompt")
    }

    pub fn iter(&self) -> impl Iterator<Item = &LoadedPrompt> {
        PromptId::ALL.into_iter().map(|id| self.get(id))
    }

    /// The agent's instructions.
    pub fn instructions(&self) -> String {
        self.get(PromptId::Instructions).text(&json!({}))
    }

    /// The research request for `topic`, with the note on attached documents when there are some.
    pub fn research_request(&self, topic: &str, documents_attached: bool) -> String {
        let mut request = self
            .get(PromptId::ResearchRequest)
            .text(&json!({ "topic": topic }));
        if documents_attached {
            request.push_str("\n\n");
            request.push_str(&self.get(PromptId::AttachedDocuments).text(&json!({})));
        }
        request
    }

    /// The request for the structured audit.
    pub fn audit_request(&self) -> String {
        self.get(PromptId::AuditRequest).text(&json!({}))
    }

    /// The version of each prompt read from Langfuse, by name, for the trace's metadata.
    pub fn versions(&self) -> Value {
        Value::Object(
            self.iter()
                .map(|prompt| (prompt.id.name().to_owned(), json!(prompt.version())))
                .collect(),
        )
    }

    /// The attributes that link the agent's generations to the Langfuse prompt of its
    /// instructions, for the agent's `trace_attributes`; none for built-in instructions.
    ///
    /// Strands puts its agent's `trace_attributes` on every span of the agent (Langfuse links only
    /// its generations) and not on the spans of the agents its tools build, such as `web_fetch`'s.
    pub fn link_attributes(&self) -> Option<BTreeMap<String, AttributeValue>> {
        let instructions = self.get(PromptId::Instructions);
        let version = instructions.version()?;
        Some(BTreeMap::from([
            (
                OBSERVATION_PROMPT_NAME.to_owned(),
                AttributeValue::from(instructions.id.name()),
            ),
            (
                OBSERVATION_PROMPT_VERSION.to_owned(),
                AttributeValue::from(version),
            ),
        ]))
    }
}

/// One prompt from Langfuse, or its built-in text with the reason.
async fn load_prompt(client: &LangfuseClient, id: PromptId) -> LoadedPrompt {
    let (prompt, origin) = match read_or_create(client, id).await {
        Ok(found) => found,
        Err(reason) => return LoadedPrompt::built_in(id, reason),
    };
    match id.check(&prompt) {
        Ok(()) => LoadedPrompt { id, prompt, origin },
        Err(problem) => {
            LoadedPrompt::built_in(id, format!("version {} {problem}", prompt.version()))
        }
    }
}

async fn read_or_create(
    client: &LangfuseClient,
    id: PromptId,
) -> Result<(Arc<Prompt>, Origin), String> {
    let name = id.name();
    let options = GetPromptOptions::default().with_label(PROMPT_LABEL);
    match client.prompts.get_cached(name, &options).await {
        Ok(prompt) => return Ok((prompt, Origin::Langfuse)),
        Err(LangfuseError::NotFound { .. }) => {}
        Err(error) => return Err(error.to_string()),
    }
    // A 404 also means that no version has the label: only a prompt that does not exist at all is
    // created, so that no version of somebody else's is promoted to `production`.
    let params = ListPromptsV3Params {
        name: Some(name.to_owned()),
        ..Default::default()
    };
    let existing = client
        .prompts
        .list_v3(&params)
        .await
        .map_err(|error| error.to_string())?;
    if existing.data.iter().any(|prompt| prompt.name == name) {
        return Err(format!("no version is labelled {PROMPT_LABEL}"));
    }
    let request = CreatePromptRequest::Text {
        name: name.to_owned(),
        prompt: id.built_in_text(),
        config: None,
        labels: Some(vec![PROMPT_LABEL.to_owned()]),
        tags: Some(vec![PROMPT_TAG.to_owned()]),
        commit_message: Some("Created by strands-agent from its built-in text".to_owned()),
    };
    let created = client
        .prompts
        .create(&request)
        .await
        .map_err(|error| error.to_string())?;
    Ok((Arc::new(created), Origin::Created))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn langfuse_text(id: PromptId, version: i64, text: &str) -> LoadedPrompt {
        let base = BasePrompt {
            name: id.name().to_owned(),
            version,
            ..Default::default()
        };
        LoadedPrompt {
            id,
            prompt: Arc::new(Prompt::Text {
                base,
                prompt: text.to_owned(),
            }),
            origin: Origin::Langfuse,
        }
    }

    #[test]
    fn built_in_prompts_keep_the_original_texts() {
        let prompts = Prompts::built_in("no Langfuse");
        assert_eq!(
            prompts.instructions(),
            format!("{RESEARCH_METHOD}\n\n{TOOL_PROTOCOL}")
        );
        assert_eq!(
            prompts.research_request("Why {{x}}?", false),
            "Research the following question or topic and produce the report:\n\nWhy {{x}}?"
        );
        assert_eq!(
            prompts.research_request("Q", true),
            "Research the following question or topic and produce the report:\n\nQ\n\n\
             Documents are attached to this session; call `list_attached_documents`."
        );
        assert_eq!(prompts.audit_request(), AUDIT_REQUEST);
        assert!(prompts.iter().all(|prompt| prompt.version().is_none()));
        assert_eq!(
            prompts.versions()["strands-agent/instructions"],
            Value::Null
        );
    }

    #[test]
    fn langfuse_prompts_replace_the_built_in_ones() {
        let prompts = Prompts::new(vec![
            langfuse_text(PromptId::ResearchRequest, 4, "Investigate: {{ topic }}"),
            langfuse_text(PromptId::AuditRequest, 2, "Audit it."),
        ]);
        assert_eq!(
            prompts.research_request("HNSW vs IVF", false),
            "Investigate: HNSW vs IVF"
        );
        assert_eq!(prompts.audit_request(), "Audit it.");
        assert_eq!(
            prompts.get(PromptId::AuditRequest).describe(),
            "strands-agent/audit-request v2"
        );
        assert_eq!(prompts.versions()["strands-agent/research-request"], 4);
        // Not given: built-in.
        assert_eq!(
            prompts.instructions(),
            PromptId::Instructions.built_in_text()
        );
    }

    #[test]
    fn checks_the_prompts_read_from_langfuse() {
        let text = |text: &str| Prompt::Text {
            base: BasePrompt::default(),
            prompt: text.to_owned(),
        };
        assert!(
            PromptId::ResearchRequest
                .check(&text("Research {{topic}}"))
                .is_ok()
        );
        assert_eq!(
            PromptId::ResearchRequest
                .check(&text("Research it"))
                .unwrap_err(),
            "does not use {{topic}}"
        );
        assert!(PromptId::Instructions.check(&text("Be careful.")).is_ok());
        let chat = Prompt::Chat {
            base: BasePrompt::default(),
            prompt: vec![],
        };
        assert!(
            PromptId::AuditRequest
                .check(&chat)
                .unwrap_err()
                .contains("chat prompt")
        );
    }

    #[test]
    fn links_only_instructions_read_from_langfuse() {
        assert!(Prompts::built_in("no Langfuse").link_attributes().is_none());
        let prompts = Prompts::new(vec![langfuse_text(
            PromptId::Instructions,
            3,
            "Be careful.",
        )]);
        let link = prompts.link_attributes().unwrap();
        assert_eq!(
            link[OBSERVATION_PROMPT_NAME],
            AttributeValue::from("strands-agent/instructions")
        );
        assert_eq!(
            link[OBSERVATION_PROMPT_VERSION],
            AttributeValue::from(3_i64)
        );
    }

    #[test]
    fn describes_where_each_prompt_comes_from() {
        assert_eq!(
            LoadedPrompt::built_in(PromptId::Instructions, "HTTP 500").describe(),
            "strands-agent/instructions (built-in: HTTP 500)"
        );
        let mut created = langfuse_text(PromptId::Instructions, 1, "x");
        created.origin = Origin::Created;
        assert_eq!(
            created.describe(),
            "strands-agent/instructions v1 (created)"
        );
    }
}
