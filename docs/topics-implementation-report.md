# Langfuse Topics in the Rust SDK: implementation report

Source announcement: [Langfuse launches Topics](https://langfuse.com/blog/introducing-topics).
Feature docs: [Topics](https://langfuse.com/docs/observability/features/topics).
Checked against the working tree on top of `b8f50cd` (`api/openapi.yml` from 2026-12-04).
This report changes no code.

## 1. Summary

- Topics is a server-side feature. Langfuse summarizes each finished trace per
  facet (Intent, Sentiment, Outcome, Issues), embeds the summaries, clusters
  them and names the clusters. Setup (facets, models, filters, sampling) is done
  in the Langfuse UI. The public API for Topics is read-only.
- An SDK therefore has two jobs: read Topics results through
  `/api/public/unstable/topic-*`, and send traces that Topics can summarize.
- The SDK already covers the read API. All 8 Topics operations of the
  2026-12-04 spec are implemented in `src/api/unstable_topics.rs`, behind the
  `unstable` feature, with blocking wrappers, wiremock tests, an example and
  audit rows. The tracing side (generations with input and output, trace name,
  tags, environment, masking) already exists in `src/otel/`.
- What is left:
  1. Commit the uncommitted change that makes the topic-map fields optional
     (review issue 2 in `semantic-review/`). Its code, test and CHANGELOG entry
     are already in the working tree.
  2. Release the SDK as 0.12.0, because the Topics changes are breaking.
  3. Update `langfuse-cli`: it still exposes the removed topic-rules endpoints
     and has no topic-map commands.
  4. Small documentation fixes ("closed beta" is now "public beta").
  5. Optional ergonomics: `_pages` streams for summaries and assignments, typed
     status parameters, a typed filter helper.

## 2. What Topics is, from the SDK's point of view

| Concept | Meaning | API representation |
| --- | --- | --- |
| Facet | A question asked of every trace. Built-in: Intent, Sentiment, Outcome, Issues. Custom facets are announced as "coming soon". | `TopicFacet` (`is_built_in`, `active`, `version`, `prompt`, `live_map_ids`) |
| Live map | A filtered, sampled set of traces, analyzed continuously and re-clustered daily or on **Refresh map**. | `TopicMap` with `kind = live`, id `live_<id>` |
| Snapshot | A one-off analysis of a fixed time window. | `TopicMap` with `kind = snapshot`, id `snapshot_<id>`, `window`, `status` |
| Topic | A named cluster of facet summaries within one map and facet. Keeps its `stableId` across refreshes. | `Topic`, `TopicWithStatus` |
| Summary | One facet summary of one trace, or a state such as `not_applicable`. | `TopicSummary`, `TopicSummaryState` |
| Assignment | The topic a trace belongs to for one map and facet, or `outlier`. | `TopicAssignment`, `TopicAssignmentStatus` |

Pipeline per facet: wait until the trace is finished (default: 10 minutes after
the last observation arrived), summarize it with the summary model, embed the
summary, cluster the embeddings, name the clusters with the grouping model.

Facts that limit what an SDK can offer:

- There are no endpoints to create or edit maps, facets or model settings, or
  to trigger a refresh. A Rust "set up Topics" API cannot be built today.
- Models come from the project's LLM connections and are billed by the
  provider. Each new facet summary is one Langfuse billable unit, already
  exposed as `topic_facet_summaries` in `src/models/unstable_billable_units.rs`.
- Self-hosted Langfuse needs v4.86.0 or later for Topics. The spec does not say
  which server version introduced the topic-map response shape used here.

## 3. Current state of the SDK

### 3.1 Operations

| Operation | Route | SDK method | Test (`tests/api_unstable_topics_tests.rs`) |
| --- | --- | --- | --- |
| `unstable_topics_listMaps` | `GET /api/public/unstable/topic-maps` | `list_maps`, `list_maps_pages` | `list_maps_with_kind_and_get_map` |
| `unstable_topics_getMap` | `GET /api/public/unstable/topic-maps/{mapId}` | `get_map` | `list_maps_with_kind_and_get_map` |
| `unstable_topics_listFacets` | `GET /api/public/unstable/topic-facets` | `list_facets`, `list_facets_pages` | `list_facets_with_filter` |
| `unstable_topics_getFacet` | `GET /api/public/unstable/topic-facets/{facetId}` | `get_facet` | `get_facet` |
| `unstable_topics_list` | `GET /api/public/unstable/topics` | `list` | `list_topics_with_window_and_order`, `list_topics_without_shared_window` |
| `unstable_topics_get` | `GET /api/public/unstable/topics/{topicStableId}` | `get` | `get_topic_flattens_topic_fields` |
| `unstable_topics_listSummaries` | `GET /api/public/unstable/topic-summaries` | `list_summaries` | `list_summaries_with_cursor` |
| `unstable_topics_listAssignments` | `GET /api/public/unstable/topic-assignments` | `list_assignments` | `list_assignments_last_page` |

The topic-rules operations (`listRules`, `getRule`) and
`GET /topics/{topicId}` were removed from the spec and from the SDK in the same
refresh. `api/operation-coverage-audit.md` records the removal.

### 3.2 Wiring required by `CLAUDE.md`

| Item | Where | Status |
| --- | --- | --- |
| Models | `src/models/unstable_topics.rs`, registered in `src/models/mod.rs` | Done |
| Client and query structs | `src/api/unstable_topics.rs`, registered in `src/api/mod.rs` | Done |
| Field on `LangfuseClient` | `src/lib.rs:392`, built at `src/lib.rs:566` | Done |
| Field in `client_with_custom_config` | `tests/config_tests.rs:370` | Done |
| Paths through `encode_path_segment` | `get_map`, `get_facet`, `get` | Done |
| `_pages` companions and pagination wiring | `list_maps_pages`, `list_facets_pages`; `tests/pagination_tests.rs:457-483` | Done for page-based lists (see 4.5 for the others) |
| Enum serde tests | `tests/serde_unstable_tests.rs:231` (`topic_enums`) | Done |
| Blocking wrappers | `src/blocking/api.rs:1380` (generated; `unstable_topics.rs` is in the `UNSTABLE` set of `scripts/generate_blocking.py`) | Done |
| Example | `examples/unstable/topics.rs`, `[[example]] unstable_topics` in `Cargo.toml`, `examples/EXAMPLES.md`, README table | Done |
| Coverage audit | `api/operation-coverage-audit.md` rows 113-117 and 132-134 (renumbered in the working tree) | Done |
| CHANGELOG | `[Unreleased]`: Added, Breaking (unstable), the `Option` note (uncommitted), Removed | Done |

### 3.3 Work in progress in the working tree

The review in `semantic-review/2026-12-04-215626-pr-chore-update-all.md`
(issue 2) found that the new topic-map fields were required. Against a server
older than the 2026-12-04 spec, `list`, `get`, `list_summaries` and
`list_assignments` would then fail to deserialize. The uncommitted diff fixes
this:

- `src/models/unstable_topics.rs`: these fields are now `Option`, each with a
  doc line "`None` from servers older than the 2026-12-04 spec":
  - `Topic.stable_id`, `map_id`, `map_kind`, `map_name`, `clustering_run_id`
  - `TopicFacetCounts.map_id`, `map_kind`, `map_name`, `window`
  - `TopicSummary.created_at`
  - `TopicAssignmentTopic.stable_id`
  - `TopicAssignment.map_id`, `map_kind`, `map_name`, `created_at`
- `tests/api_unstable_topics_tests.rs`: a new test,
  `responses_of_older_servers_still_parse`, feeds the old rule/run shape to
  `list`, `list_summaries` and `list_assignments`.
- `examples/unstable/topics.rs`: skips `get` when no `stable_id` is returned and
  passes `map_id` through as an `Option`.
- `CHANGELOG.md`: an **Unstable** entry says that these fields are `Option`s and
  that responses of older servers keep parsing.

`cargo test --features unstable --test api_unstable_topics_tests --test serde_unstable_tests`
passed on the tree as of this report (9 and 8 tests).

The tree also has uncommitted changes unrelated to Topics. They address other
review issues: TLS roots (`Cargo.toml`, `src/http.rs`, `src/gateway.rs`,
`docs/build-footprint.md`), decision-model evaluator tests, billable units, and
the audit and `API-UPDATE-CHECK.md` counts. These files changed while this
report was being written, so check `git status` before relying on this section.

## 4. Remaining work

### 4.1 Finish the compatibility change (priority: high)

1. The CHANGELOG entry now exists in the working tree. One detail is missing
   from it: on older servers `stable_id` is `None`, so callers cannot pass it to
   `get`. Point 2 would remove that limit.
2. Decide whether to read the old ids. The old `Topic.id` and
   `TopicAssignmentTopic.id` had the same meaning as `stableId` ("stable id,
   kept across map updates"), and the old `GET /topics/{topicId}` has the same
   path shape as the new `GET /topics/{topicStableId}`. Adding
   `#[serde(alias = "id")]` to both `stable_id` fields would give users of old
   servers a working `get`. Before choosing this, consider two caveats:
   - serde fails with a duplicate-field error if a server ever sends both `id`
     and `stableId`.
   - `TopicWithStatus` flattens `Topic`, so the test should cover `get` as well
     as `list`.

   Do not alias `processedAt`/`assignedAt` to `createdAt` or `runId` to
   `clusteringRunId`. Their meanings differ, and `None` describes the data
   honestly.
3. Run the full checks before committing:
   `cargo test --all-features` and
   `cargo clippy --workspace --all-targets --all-features -- -D warnings`.
   The model change touches no public method, so `src/blocking/api.rs` stays
   the same. Run `python3 scripts/generate_blocking.py` anyway and check that
   `git diff src/blocking/api.rs` is empty.

### 4.2 Release (priority: high)

The Topics changes rename fields (`id` to `stable_id`), remove methods
(`list_rules`, `get_rule`) and change types (`TopicList.window` and the map
fields are now `Option`). The reqwest 0.13 bump in the same release is also
public-API breaking. Release the SDK as 0.12.0:

- Bump `version` in `[workspace.package]` and the `=x.y.z` pin of
  `langfuse-rust-sdk-macros` in `[workspace.dependencies]` together.
- Move `[Unreleased]` to `[0.12.0]` in `CHANGELOG.md`.
- Follow `PUBLISHING.md`: publish the macros crate first.

### 4.3 Documentation fixes (priority: medium)

- `src/api/unstable_topics.rs:1` and `src/models/unstable_topics.rs:1` say
  "closed beta". Topics has been in public beta since the launch, and the spec
  descriptions say so. Change both to "public beta".
- In the `src/api/unstable_topics.rs` module docs, state the API rules that
  callers trip over (all from the spec descriptions):
  - Without a map parameter, `list` and `list_assignments` read live maps only.
    Snapshots need `map_id`, `map_kind` or `map_name`.
  - `map_name` and `map_kind` match at most the newest 100 snapshots. Older
    snapshots need `map_id`.
  - The live-map window defaults to the last 7 days, is at most 30 days and is
    floored by the plan's data access window.
  - For summaries and assignments, maps with different windows and no explicit
    timestamps return 400 `invalid_query` with the candidate map ids, readable
    through `UnstablePublicApiError::from_error`.
  - A `filter` holds at most 100 `traceId` values.
  - A short or empty page of summaries or assignments can still carry a cursor.
    `TopicResultListMeta` already says this.
- Optionally, add a "Topics" subsection to the README that links the feature
  docs and lists the instrumentation requirements of section 5.

### 4.4 `langfuse-cli` (priority: high, after the SDK release)

The CLI depends on `langfuse-rust-sdk = "0.11.4"` from crates.io, so it still
has the old Topics surface:

| Problem | Location |
| --- | --- |
| `unstable-topic-rules list/get` call endpoints that no longer exist (404 on current servers) | `langfuse-cli/src/api/unstable_topics.rs:202-231`, `langfuse-cli/src/api/mod.rs:371-372` |
| `unstable-topics get` uses the path parameter `topicId`; the spec now names it `topicStableId` | `langfuse-cli/src/api/unstable_topics.rs:177,182` |
| No `unstable-topic-maps list/get` | missing |
| No flags for the new query parameters: `name`, `active` (facets); `mapId`, `mapName`, `mapKind`, `facetId`, `facetName` (topics, summaries, assignments); `topicStableId`, `topicName`, `traceId`, `state`, `assignmentStatus`, `status` (summaries, assignments) | `langfuse-cli/src/api/unstable_topics.rs` |
| Help texts say "closed beta" and "rule" | `langfuse-cli/src/api/mod.rs:367-376`, `langfuse-cli/src/api/unstable_topics.rs:343-377` |

Steps, following `langfuse-cli/CLAUDE.md`:

1. Bump the SDK dependency to 0.12.0. Update `execute::SDK_VERSION` and
   `api::SPEC` with it.
2. Fix the struct literals of the SDK params. For example, `ListTopicFacetsParams`
   is built at `unstable_topics.rs:58-62` without `..Default::default()`, so it
   will not compile once the SDK adds `name` and `active`.
3. Remove the `Rules` resource and its fixture entries.
4. Add a `topic-maps` resource: `list` with `--kind`, `--name`, `--enabled`,
   `--status`, `--filter`, page flags and `--all`; `get` with `map_id =>
   "mapId"`. Take the resource name from the official CLI
   (`npx @langfuse/cli api schema --json`). It is probably
   `unstable-topic-maps`, following the path.
5. Add the new query flags. `--map-kind` can use `args::wire::<TopicMapKind>`.
6. Update `tests/fixtures/commands.json`, add wiremock cases to
   `tests/api_tests.rs` and update `CHANGELOG.md`.

Responses are passed through as `serde_json::Value`, so the response shape
changes need no CLI work.

### 4.5 Optional ergonomics (priority: low)

These go beyond the spec. Each one needs a separate decision.

- **Streams for summaries and assignments.** `TopicSummaryList` and
  `TopicAssignmentList` carry a `window` next to `data` and `meta`, so they do
  not fit `CursorPaginated<T>`, and `paginate_cursor` cannot drive them. The
  same applies to `TopicList` (page-based, with `window` and `facets`). There
  are two options:
  - Add a crate-private generic pager over a small trait (items plus next
    cursor), and implement it for the two list types. Then add
    `list_summaries_pages` and `list_assignments_pages`, the
    `impl_cursor_query!` lines for their params, and routes in
    `tests/pagination_tests.rs`. Leave the public `paginate_cursor` unchanged.
  - Keep manual paging and document a loop in the module docs.

  A stream must stop only on a null, empty or repeated cursor, as
  `paginate_cursor` does. It must not stop on a short page.
- **Typed status parameters.** `ListTopicSummariesParams.state`,
  `assignment_status`, `ListTopicAssignmentsParams.status` and
  `ListTopicMapsParams.status` are `String`. Request-only enums (for example
  `TopicSummaryStateFilter`) would catch typos at compile time. This is a
  breaking change to an unstable API, so do it in the 0.12.0 release or not at
  all.
- **Typed filter.** Every `filter` is a JSON `String`. A helper that takes
  `&[DashboardWidgetFilter]` and returns the JSON (`serde_json::to_string`)
  follows the convention for JSON-in-query parameters and saves callers from
  building JSON by hand.

## 5. For SDK users: producing traces Topics can analyze

Topics only works if the traces contain model messages on `GENERATION`
observations. What that means with this SDK:

| Requirement (from the Topics docs) | How to meet it with the SDK |
| --- | --- |
| Model inputs and outputs on `GENERATION` observations | `ObservationType::Generation` with `set_input` / `set_output`. The OpenAI (`src/openai.rs`) and Bedrock (`src/bedrock.rs`) wrappers already record generations with input and output. |
| Traces that can be filtered per agent or environment (one live map per agent is the recommended setup) | `PropagatedAttributes::with_trace_name`, `with_tags`, `with_environment`, through `propagate_attributes` |
| The trace is complete when Topics reads it | Topics waits until no observation has arrived for the trace readiness delay (default 10 minutes). Long-running agents should flush steadily, or the project should raise **Trace readiness**. Call `flush` before a short-lived process exits. |
| No sensitive data sent to the summary and embedding models | `TracingOptions::with_mask` (or `with_mask_otel_spans`) masks data before export. Topics forwards trace content to the configured LLM provider. |

Minimal manual instrumentation (feature `otel`):

```rust
use langfuse_rust_sdk::otel::{ObservationType, PropagatedAttributes, TracingOptions, propagate_attributes};
use serde_json::json;

let tracer = client.tracer(TracingOptions::default().with_mask(|value| redact(value)))?;
let attributes = PropagatedAttributes::default()
    .with_trace_name("support-agent")
    .with_environment("production")
    .with_tag("eu");

propagate_attributes(attributes, async {
    let generation = tracer.start_observation("answer", ObservationType::Generation);
    generation.set_input(&json!([{"role": "user", "content": question}]));
    // ... call the model ...
    generation.set_model("gpt-4o").set_output(&json!({"role": "assistant", "content": answer}));
    generation.end();
})
.await;
tracer.flush().await;
```

`redact`, `question` and `answer` stand for application code.

## 6. For SDK users: reading Topics from an agent or a job

The workflow described in the announcement is to start from topics and load
full traces only where needed. With the SDK it looks like this (feature
`unstable`):

```rust
use langfuse_rust_sdk::api::observations::ListObservationsParams;
use langfuse_rust_sdk::api::unstable_topics::{
    ListTopicAssignmentsParams, ListTopicMapsParams, ListTopicsParams,
};
use langfuse_rust_sdk::models::unstable_topics::{TopicMapKind, TopicsOrderBy};

// 1. The live map of one agent.
let maps = client.unstable_topics.list_maps(&ListTopicMapsParams {
    kind: Some(TopicMapKind::Live),
    name: Some("support-agent".into()),
    ..Default::default()
}).await?;
let map_id = maps.data.first().map(|m| m.id.clone()).ok_or("no live map")?;

// 2. Its largest Issues topics over the default 7-day window.
let issues = client.unstable_topics.list(&ListTopicsParams {
    map_id: Some(map_id.clone()),
    facet_name: Some("Issues".into()),
    order_by: Some(TopicsOrderBy::TraceCountDesc),
    limit: Some(5),
    ..Default::default()
}).await?;

// 3. The traces of the largest topic.
let top = issues.data.first().ok_or("no topics yet")?;
let assignments = client.unstable_topics.list_assignments(&ListTopicAssignmentsParams {
    map_id: Some(map_id.clone()),
    topic_stable_id: top.stable_id.clone(),
    status: Some("assigned".into()),
    limit: Some(20),
    ..Default::default()
}).await?;

// 4. Full content for a few of them only.
for assignment in assignments.data.iter().take(3) {
    let observations = client.observations.list(&ListObservationsParams {
        trace_id: Some(assignment.trace_id.clone()),
        fields: Some("core,basic,io".into()),
        ..Default::default()
    }).await?;
    // inspect observations.data
}
```

Other patterns built on the same calls:

- **Topics of one trace:** `list_assignments` with `trace_id`. Without
  timestamps, the trace is read at its own start time within the last 93 days.
- **Coverage per facet:** `TopicList.facets[*].counts` gives assigned, outlier,
  awaiting-map, not-applicable, insufficient-input, empty-input and
  input-too-large counts per map and facet.
- **From an issue topic to an evaluator:** read a few summaries with
  `list_summaries` (`topic_stable_id`, `truncate_summaries: Some(true)`), then
  create a targeted evaluator with the existing `evaluators` and
  `evaluation_rules` clients.
- **Error handling:** a project without Topics answers 404 (the example handles
  `LangfuseError::NotFound`). Validation errors carry
  `UnstablePublicApiError` details.

## 7. Verification plan

```sh
cargo test --features unstable --test api_unstable_topics_tests --test serde_unstable_tests
cargo test --features unstable,blocking --test pagination_tests --test blocking_tests --test config_tests
cargo test --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
python3 scripts/generate_blocking.py && git diff --exit-code src/blocking/api.rs
python3 scripts/update_openapi.py --dry-run     # is the Topics spec still current?
cargo run --example unstable_topics --features unstable   # against a project with Topics set up
```

For the CLI, after the SDK release, in `langfuse-cli/`:

```sh
cargo test
cargo test --no-default-features
cargo clippy --all-targets --all-features -- -D warnings
```

## 8. Risks and open questions

- **API stability.** Every Topics endpoint is under `/api/public/unstable` and
  "may change without notice". The rules-to-maps change already broke the
  shape once. Run `scripts/update_openapi.py --dry-run` often while Topics is
  in beta.
- **Minimum server version.** The spec does not say which Langfuse version
  introduced the topic-map shape. With the `Option` fields the SDK reads both
  shapes. Older servers may ignore or reject the map-scoped query parameters,
  and this is untested. Ask upstream or test against a self-hosted instance
  before stating a version in the CHANGELOG.
- **Custom facets.** These are announced as "coming soon". `TopicFacet` already
  has `is_built_in` and `prompt`, so custom facets should read without changes.
  If the API adds endpoints to create facets or maps, they would be the first
  Topics write operations. They would need request models with `new(...)`
  constructors, the POST retry rules of `src/retry.rs`, and blocking wrappers.
- **Concurrent edits.** The working tree has uncommitted changes, both for
  Topics and for other review issues. Commit or review them before starting any
  of the work above, so the Topics work does not mix with the rest.

## Sources

- https://langfuse.com/blog/introducing-topics
- https://langfuse.com/docs/observability/features/topics
- `api/openapi.yml`, paths `/api/public/unstable/topic-maps` to
  `/api/public/unstable/topic-assignments` and schemas `unstableTopic*`
- `api/openapi-updates.txt`, `api/operation-coverage-audit.md`, `CHANGELOG.md`
- `semantic-review/2026-12-04-215626-pr-chore-update-all.md`
