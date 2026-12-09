# strands-agent: a research agent on the Strands Harness in Rust

A research CLI built on the [Strands Harness and Harness SDK for Rust](https://strandsagents.com/blog/strands-agents-rust-harness-sdk/)
(`strands-harness` and `strands` 0.1.0). Give it a question or topic. The agent:

1. breaks it into 3-5 sub-questions,
2. gathers evidence from attached documents, `web_search`, `web_fetch` and any MCP tools, preferring primary sources,
3. records every source, claim and quote in a research ledger,
4. writes a report structured by sub-question with inline citations and a "Confidence and gaps" section,
5. checks every citation against the ledger before sending, replacing secondary sources with primary ones where it can
   and flagging claims that have no stronger source,
6. fills in a structured audit of the report.

The research instructions are in [`src/prompt.rs`](src/prompt.rs) and the ledger tools in [`src/ledger.rs`](src/ledger.rs).
When Langfuse credentials are configured, every run is also a Langfuse trace and the prompts are read from Langfuse:
see [Tracing with Langfuse](#tracing-with-langfuse) and [Prompts in Langfuse](#prompts-in-langfuse).

## Harness features used

| Feature from the blog post | Where |
|---|---|
| `create_harness` with `instructions`, `model`, `effort` | `main.rs` |
| Custom tools with `#[tools]` on a stateful struct | `ledger.rs`: `list_attached_documents`, `register_sub_questions`, `record_source`, `record_evidence`, `flag_claim`, `review_ledger` |
| Built-in `web_search`, `web_fetch`, `read`, `shell`, `programmatic_tool_caller`, context management | harness defaults |
| Streaming with `agent.stream` and `AgentStreamEvent` | live text, tool calls and a JSONL tool log |
| Structured output with `invoke_with` and `structured_output_schema` | `ResearchAudit` in `main.rs` |
| Sessions (`SessionConfig`) and long-term memory | `--session`, `.agent/sessions`, `.agent/memory` |
| MCP servers | `--mcp .mcp.json` |
| Telemetry: the agent's spans through a custom tracer provider (`setup_tracer`, `TracerGuard::layer`) | `main.rs`: the runs are Langfuse traces |

## Usage

```bash
cargo build
./target/debug/strands-agent "How do HNSW and IVF indexes compare for vector search?"
./target/debug/strands-agent --doc paper.pdf --doc data.csv --out findings.md "What does this paper claim and does the data support it?"
echo "Is intermittent fasting effective for weight loss?" | ./target/debug/strands-agent --effort high
```

Outputs, next to `--out` (default `research-report.md`):

- `research-report.md`: the report,
- `research-report.ledger.json`: sub-questions, sources (with kind and whether they were read in full), evidence and flagged claims,
- `research-report.audit.json`: per sub-question coverage, confidence and supporting sources, plus conflicts, gaps and unsupported claims,
- `research-report.tools.jsonl`: one line per tool call with its input and result status.

Run `--help` for every option. The default model is Claude on Amazon Bedrock (credentials from the AWS default chain,
region from `AWS_REGION`); set `--model` or `STRANDS_MODEL` to use another, such as `anthropic/claude-opus-5` or
`openai/gpt-5.6-sol`.

On Bedrock, `web_search` uses Amazon Bedrock AgentCore web search and needs the `bedrock-agentcore:InvokeWebSearch`
permission. Without it the agent can still fetch pages it knows of with `web_fetch`. `--exa-search` switches search to
Exa instead, which sends every search query to exa.ai, a third-party service.

## Tracing with Langfuse

With `LANGFUSE_PUBLIC_KEY` and `LANGFUSE_SECRET_KEY` in the environment or in a `.env` (the nearest one in the current
directory or above it; variables already set win), every run is a [Langfuse](https://langfuse.com) trace, sent with
[`langfuse-rust-sdk`](https://crates.io/crates/langfuse-rust-sdk) 0.14.1. `LANGFUSE_BASE_URL` selects the region
(default `https://cloud.langfuse.com`; US: `https://us.cloud.langfuse.com`).

```bash
./target/debug/strands-agent --user analyst-7 "How do HNSW and IVF indexes compare for vector search?"
# [langfuse] prompts: strands-agent/instructions v1, strands-agent/research-request v1, ...
# [session <id>] model bedrock/global.anthropic.claude-opus-4-6-v1
# [langfuse] project <name>, trace https://us.cloud.langfuse.com/project/<project>/traces/<trace id>
# ...
# [langfuse] sent trace https://us.cloud.langfuse.com/project/<project>/traces/<trace id>
```

This is the Langfuse guide [Integrate Langfuse with Strands](https://langfuse.com/integrations/frameworks/strands-agents),
written for Python, done in Rust in [`src/main.rs`](src/main.rs) (the tracing) and [`src/prompt.rs`](src/prompt.rs) (the prompts):

| Step of the guide (Python) | In this program (Rust) |
|---|---|
| 1. `pip install "strands-agents[otel]" langfuse` | `strands` with feature `otel`, `langfuse-rust-sdk` with feature `otel` |
| 2. `LANGFUSE_*` variables, then `get_client()` and `auth_check()` | `prepare_environment` loads `.env` with `dotenvy`; `Langfuse::connect` builds the client with `ClientConfig::from_env` and checks the keys before the run |
| 3. The agent exports through the Langfuse client, its OpenTelemetry tracer provider | `strands::telemetry::setup_tracer` registers the `LangfuseTracer`'s provider, and `TracerGuard::layer` exports the agent's `tracing` spans (target `strands::telemetry`) through it |
| 4. Run the agent | The research and the audit run in the scope of a root observation (`Run::scope`) |
| 5. View the trace | The URL is printed when the run starts and once the trace is sent |
| `@observe()` or `start_as_current_observation`, with `propagate_attributes` | `Langfuse::start_run`: the root `research` observation, started in `propagate_attributes` |
| `langfuse.flush()` | `Langfuse::shutdown` before the program exits, also after a failed run |
| Next steps: manage the prompts in Langfuse | `Prompts::load` reads them, and creates the ones that do not exist: see [Prompts in Langfuse](#prompts-in-langfuse) |
| `LANGFUSE_DEBUG=True` | `LANGFUSE_DEBUG=true` prints the SDK's debug log (requests, exports) on stderr; its warnings, such as a rejected export, are always printed |

A run is one trace:

```text
research                                    agent: the topic as input, the report as output
├── invoke_agent research-agent             span: the research
│   ├── execute_agent_loop_cycle            span: one per model call
│   │   ├── chat                            generation: messages, model, token usage, cost, prompt
│   │   └── web_search, record_source, ...  tool: arguments and result
│   └── ...                                 (web_fetch's own model call is a child of web_fetch)
├── memory.inject, memory.search            span: the harness's long-term memory
└── invoke_agent research-agent             span: the audit, unless --no-audit
```

Every observation of the trace carries:

| Langfuse field | Value |
|---|---|
| Session | The Strands session: a run resumed with `--session` joins the session of the runs before it |
| User | `--user <id>`; none without it |
| Tags | `strands-agent` |
| Metadata | `model` and `effort` (when set); the root also has the attached `documents` and the version of each prompt (`prompts`, `null` for a built-in text) |
| Version | The crate version |
| Trace name | `research` |

- **Langfuse is optional.** Without the keys, with keys the API rejects or without network, the program prints
  `[langfuse] tracing is off: <reason>` and otherwise runs the same.
- **Two Strands settings.** When Langfuse is configured, the program sets them unless they are set already:
  `LANGFUSE_BASE_URL` (Strands records message content as span attributes only when it sees this variable) and
  `OTEL_SEMCONV_STABILITY_OPT_IN=gen_ai_latest_experimental` (messages in `gen_ai.input.messages` and
  `gen_ai.output.messages`, tool calls in `gen_ai.tool.call.arguments` and `gen_ai.tool.call.result`, which Langfuse
  shows as input and output; the older conventions put them in span events, which it does not).
- **Only the agent's spans are sent.** Other libraries' `tracing` spans, such as the AWS SDK's, stay out of the trace.
- **A failed run** has level `ERROR` and the error message on its root and on the observation that failed.
- The SDK's other variables apply, such as `LANGFUSE_TRACING_ENVIRONMENT`, `LANGFUSE_SAMPLE_RATE` and
  `LANGFUSE_TRACING_ENABLED=false`.
- **What leaves the machine:** the topic, the system prompt, every message and model reply, every tool call with its
  arguments and result (search results, fetched pages, the documents the agent reads), the ledger's tool results, the
  report and the audit, sent to the Langfuse project of the keys.

## Prompts in Langfuse

With Langfuse, the program reads every text it sends to the model from
[Langfuse prompt management](https://langfuse.com/docs/prompt-management/get-started): the version labelled
`production` of four text prompts in the `strands-agent` folder. A prompt that does not exist there yet is created from
its built-in text in [`src/prompt.rs`](src/prompt.rs), labelled `production` and tagged `strands-agent`, so the first run
against a project creates them all:

| Prompt | Built-in text | Variables | Sent as |
|---|---|---|---|
| `strands-agent/instructions` | `RESEARCH_METHOD` and `TOOL_PROTOCOL` | | the agent's instructions, after the harness's system prompt |
| `strands-agent/research-request` | `RESEARCH_REQUEST` | `{{topic}}` | the research request |
| `strands-agent/attached-documents` | `ATTACHED_DOCUMENTS` | | added to the request when documents are attached (`--doc`) |
| `strands-agent/audit-request` | `AUDIT_REQUEST` | | the request for the structured audit |

```text
[langfuse] prompts: strands-agent/instructions v1 (created), strands-agent/research-request v1 (created), ...   first run
[langfuse] prompts: strands-agent/instructions v3, strands-agent/research-request v1, ...                       later runs
```

- **To change a prompt**, create a new version in Langfuse and label it `production`; the next run uses it. To go back,
  move the label to an older version.
- **The research agent's generations are linked to the version of `strands-agent/instructions`** they ran with, so
  Langfuse shows per version the generations, their latency and cost. The generations of `web_fetch`'s own model calls
  have another system prompt and are not linked.
- **When a prompt cannot be used**, the program uses its built-in text and says why on the `[langfuse] prompts:` line:
  Langfuse cannot be reached or rejects the keys, the prompt exists but no version is labelled `production` (the
  program never creates a version of an existing prompt), it is a chat prompt, or `research-request` does not use
  `{{topic}}`. Without Langfuse, every prompt is the built-in text.
- The tool descriptions (`ledger.rs`) and the audit schema (`ResearchAudit` in `main.rs`) are not prompts: they stay in
  the code.
