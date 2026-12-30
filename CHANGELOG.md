# Changelog

All notable changes to this crate are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the crate uses
[Semantic Versioning](https://semver.org/) (pre-1.0: minor versions may break).

## [0.15.2] - 2026-12-30

`api/openapi.yml` follows the spec served by Langfuse Cloud on 2026-12-30:
144 operations (29 unstable), unchanged.

### Added

- Saved dashboard time range (feature `unstable`): `default_date_range` on
  `Dashboard`, `CreateDashboardRequest` and `UpdateDashboardRequest`, a
  rolling preset (`5m` … `1y`) or a fixed `<fromMs>-<toMs>`. On update, `None`
  keeps the saved range and `Some(None)` removes it. Struct literals of
  `CreateDashboardRequest` need the new field; those of
  `UpdateDashboardRequest` need `..Default::default()`.
- Fixed bucket sizes `Hour`, `Day`, `Week` and `Month` in
  `DashboardTimeBuckets` (feature `unstable`), parsed until now as `Unknown`.

### Changed

- The doc comment of `CreateApiKeyRequest::role` no longer says the field
  needs role selection enabled on the deployment; `None` gives the default
  project API key permissions (`LEGACY_PROJECT_API_KEY`).

## [0.15.1] - 2026-12-23

`api/openapi.yml` follows the spec served by Langfuse Cloud on 2026-12-23:
144 operations (29 unstable), up from 141.

### Added

- `audit_log_export` client (organization-scoped key): `get`, `upsert` and
  `delete` on `/api/public/organizations/audit-log-export`, also in the
  `blocking` client. `UpsertAuditLogExportRequest::new(..)` takes the
  required fields; the export reuses the blob storage enums and adds
  `AuditLogExportFieldGroup`. `get` without an export is
  `LangfuseError::NotFound`.
- `y_scale` (`DashboardWidgetYScale`: `Linear`, `Log`) on
  `DashboardWidgetChartConfig` and `DashboardWidgetChartConfigInput` (feature
  `unstable`); `None` means linear. Struct literals of
  `DashboardWidgetChartConfigInput` need `..Default::default()`.

### Changed

- The `organization_admin` example prints the audit log export.

## [0.15.0] - 2026-12-18

`api/openapi.yml` follows the spec served by Langfuse Cloud on 2026-12-18:
the Topics write operations. 141 operations (29 unstable), up from 134 (22).

### Added

- Topics writes (feature `unstable`) on `unstable_topics`: `preview_map`,
  `create_map` (`CreateTopicMapRequest::Live` or `::Snapshot`), `update_map`,
  `delete_map`, `refresh_map`, `create_facet` and `update_facet`.
- `TopicMapDetail` and `TopicFacetDetail`: the map or facet plus `url`,
  `revision` (the `if_revision` of the next edit), `automatic_processing` and
  the refresh state or output settings. `GetTopicMapParams::refresh_request_id`
  reports the attempts of a manual refresh.
- `create_map`, `create_facet`, `refresh_map` and `preview_map` are retried
  like idempotent requests: their `request_id` makes the server replay a
  repeated request.

### Changed

- **Breaking** (`unstable`): `get_map(id, &GetTopicMapParams)` returns
  `TopicMapDetail` (read the map through `.map`), and `get_facet` returns
  `TopicFacetDetail` (`.facet`). The `blocking` client changes in the same way.

## [0.14.2] - 2026-12-17

`api/openapi.yml` follows the spec served by Langfuse Cloud on 2026-12-17.

### Added

- `role` on `ApiKeySummary`, `ApiKeyResponse`, `OrganizationApiKey` and
  `CreateApiKeyRequest`.
- The `email` filter of `organizations.get_memberships` (`GetMembershipsParams`).
- Dashboard widget `thresholds` (feature `unstable`).

### Changed

- **Breaking**: `organizations.get_memberships` takes `&GetMembershipsParams`;
  use `get_memberships(&Default::default())`.

## [0.14.1] - 2026-12-08

### Added

- `code_evaluators` example.

## [0.14.0] - 2026-12-08

`api/openapi.yml` follows the spec served by Langfuse Cloud on the evening of
2026-12-08: trace evaluation rules.

### Added

- `CreateEvaluationRuleRequest.target` and `EvaluationRule.target`
  (`EvaluationRuleTarget`: observation or trace), and the `target` filter of
  `evaluation_rules.list` (`ListEvaluationRulesParams`).
- `PromptVariableMappingSource::Threads` and `StringFilterOperator::IsNotEmpty`.

### Changed

- **Breaking**: `evaluation_rules.list` and `list_pages` take
  `ListEvaluationRulesParams` (was `CursorParams`). Struct literals of
  `CreateEvaluationRuleRequest` and `EvaluationRule` need `target`
  (`target: None` keeps the previous behaviour).

## [0.13.0] - 2026-12-08

`api/openapi.yml` follows the spec served by Langfuse Cloud on 2026-12-08.

### Added

- The `scope` filter of `models.list` (`ListModelsParams`); `ScimUser.display_name`
  and `active`.

### Changed

- **Breaking**: `models.list` and `list_pages` take `ListModelsParams` (was
  `PageParams`); `scim.replace_user` returns `ScimUser` (`ScimUserSummary` is
  removed); `scim.patch_user` returns `Option<ScimUser>`.

### Fixed

- `scim.patch_user` with `active: false` returned an error although it removed
  the user (the server answers 204); it now returns `Ok(None)`.

## [0.12.0] - 2026-12-08

`api/openapi.yml` follows the spec served by Langfuse Cloud on 2026-12-04:
134 operations (22 unstable), up from 121.

### Added

- `organization_models` client; `prompts.list_v3` (cursor list; the API
  deprecates the v2 list); SCIM groups, `scim.replace_user` and `patch_user`;
  decision-model evaluators; `Model.scope`.
- Unstable: topic maps (`list_maps`, `get_map`) and new Topics filters;
  dashboard widget `definition` and `revision`.

### Changed

- **Breaking**: a `DecisionModel` variant on the evaluator definition and
  request enums.
- **Breaking** (`unstable`): widget `list` and `get` return
  `DashboardWidgetRead` (use `.valid()`); topics follow the topic-map model
  (`stable_id`, `map_id` and others replace the rule and run fields).
- **Breaking**: `reqwest` 0.13, which is part of the public API
  (`ConfigBuilder::http_client`, `LangfuseError::Transport`). Its rustls uses
  aws-lc-rs, so building needs a C compiler.

### Removed

- **Breaking** (`unstable`): the topic-rules methods and types, removed from
  the API.

## [0.11.4] - 2026-11-24

`api/openapi.yml` follows the spec served by Langfuse Cloud on 2026-11-24:
121 operations (22 unstable), up from 120.

### Added

- `unstable_billable_units.get` (feature `unstable`);
  `UpdatePromptVersionRequest.remove_labels`.

### Changed

- `UpdatePromptVersionRequest.new_labels` is an `Option`; struct literals need
  `..Default::default()`.

## [0.11.3] - 2026-11-11

Examples and their documentation only.

### Added

- `examples/EXAMPLES.md`, also rendered as the docs-only module `examples`;
  on docs.rs the items show the calls the examples make.

### Fixed

- The `error_handling`, `observations` and `openai_tracing` examples.

## [0.11.2] - 2026-11-11

`api/openapi.yml` follows the spec served by Langfuse Cloud on 2026-11-11, with
no change to what the API accepts or returns.

### Changed

- Docs: a `startTime` filter condition and `from_start_time`/`to_start_time`
  should not be combined; the `value` of a `null` filter is optional
  (`EvaluationRuleFilter::Null` keeps sending `""`).

## [0.11.1] - 2026-11-11

### Changed

- `langfuse-rust-sdk-macros` builds on `syn` 3.

## [0.11.0] - 2026-11-10

### Added

- `gateway` module: `GatewayClient` for the Langfuse AI Gateway (OpenAI and
  Anthropic routes, streams, `GatewayHeaders`). With `otel` its generations
  join the current trace; with `openai`, `openai_config` serves async-openai.
  Examples `gateway` and `gateway_openai`.

## [0.10.3] - 2026-11-10

Development only: much smaller and faster builds of the repository (see
`docs/build-footprint.md`). Projects using the crate are not affected.

### Changed

- The `dev` profile has no debuginfo, and the rig and AWS SDK tests and
  examples moved to the unpublished `integration-tests/` member.

## [0.10.2] - 2026-11-10

A review against Langfuse v4 (`docs/langfuse-v4-compliance.md`).

### Fixed

- The `media` example no longer sends `parseIoAsJson=true`, which v4 rejects;
  the examples that list observations bound the query in time.
- Docs: retrying an OTLP export can duplicate observations (v4 does not
  deduplicate span IDs).

## [0.10.1] - 2026-11-10

### Fixed

- The `bedrock_tracing` example no longer sets `temperature`.

## [0.10.0] - 2026-11-10

### Added

- Amazon Bedrock integration (feature `bedrock`): traced `converse` and
  `converse_stream`.
- `usage::normalize_usage`, a port of the Python SDK's `_parse_usage_model`.
- `LangfuseError::status()`, `message()` and `ClientError`.

### Changed

- **Breaking**: HTTP errors keep the server's message, other 4xx statuses are
  `ClientError` instead of `ServerError`, and `RateLimited` has a `message`.
- Default timeouts: 5 s per attempt for `prompts.get_cached` (unless a client
  timeout was chosen), 5 s to connect, 60 s per page of
  `observations.list_pages`.
- Experiments and batch evaluations turn panics into failed items;
  observations keep their core attributes within the span attribute limit.

### Fixed

- `{:?}` of `ClientConfig` no longer prints the `Authorization` header.

## [0.9.0] - 2026-11-10

### Added

- Gzip-compressed span exports, the default (`TracingOptions::compression`).
- `TracingOptions::with_mask_otel_spans`, `traces_export_path`,
  `with_id_generator` and `with_span_exporter`; `LangfuseSpanProcessor` for
  an existing tracer provider.
- Concurrent media uploads (`media_upload_concurrency`); the release from CI
  commit variables; `OTEL_SDK_DISABLED`.

### Changed

- Proxies in front of Langfuse must accept `Content-Encoding: gzip`, or set
  `LANGFUSE_OTEL_COMPRESSION=none`.

## [0.8.0] - 2026-11-10

### Added

- `#[observe]` (feature `macros`).
- OpenAI integration (feature `openai`) and a bridge from the `tracing` crate
  (feature `tracing-layer`).
- Skills: `skills::discover_skills` and `TracingOptions::with_skills`.
- Per-request options (`RequestOptions`, `LangfuseClient::with_options`).
- Blocking client (feature `blocking`).

### Changed

- Per-call headers replace default headers of the same name instead of being
  sent twice.

## [0.7.0] - 2026-11-09

### Added

- `LangfuseClient::get_dataset` and `create_dataset_item`, which uploads
  media first.
- Experiments (`experiment` module, `run_experiment`, feature `otel`).
- Batch evaluation (`run_batched_evaluation`), resumable.

## [0.6.0] - 2026-11-09

### Added

- Background score queue (`LangfuseClient::score`) and scores from tracing
  (`Observation::score`).
- Media: the `media` module and, with `otel`, automatic upload of media in
  span attributes.

### Changed

- **Breaking**: `GetPromptOptions`, `ScoreQueueOptions`, `TracingOptions` and
  `PropagatedAttributes` are `#[non_exhaustive]`; build them from
  `Default::default()` with the `with_*` methods.
- `LangfuseTracer::flush` and `shutdown` also flush the client's scores and
  media uploads, after the spans.

## [0.5.0] - 2026-11-09

### Added

- Tracing on OpenTelemetry (feature `otel`): `LangfuseTracer`, `Observation`
  (10 types), scopes and `propagate_attributes`, and `TracingOptions::from_env`.

## [0.4.1] - 2026-11-09

### Added

- `Prompt::compile_with_json_placeholders`.

### Changed

- POST and PATCH are retried only on 408, 429, 503 and connection failures.

## [0.4.0] - 2026-11-09

### Added

- Prompt compilation (`Prompt::compile`) and cache (`PromptsClient::get_cached`).

### Changed

- **Breaking**: `BasePrompt` has an `is_fallback` field; `prompts.create`,
  `delete`, `delete_with_params` and `prompt_versions.update` invalidate the
  cached versions of the prompt.

## [0.3.0] - 2026-11-09

### Added

- `ClientConfig::from_env`, a custom `reqwest::Client`, `auth_check`,
  `trace_url` and ID helpers.
- `*_pages` streams for every list method.

### Changed

- **Breaking**: new fields on `OtelAnyValue` and `OtelSpan`;
  `ConfigBuilder::header` rejects invalid headers.

### Fixed

- A base URL with a path is kept as the prefix of every request.

## [0.2.2] - 2026-11-09

### Added

- Documentation of every public item.

## [0.2.0] - 2026-11-09

All 120 operations of `openapi.yml` (21 behind the `unstable` feature).

### Added

- Eleven sub-clients, among them `evaluators`, `metrics`, `organizations` and
  `scim`, plus the unstable dashboards, widgets and topics.

### Changed

- **Breaking**: many types follow the spec, among them scores, prompts,
  delete responses and models; most failed against the real API before.
- **Breaking**: response enums, `LangfuseClient` and `LangfuseError` are
  `#[non_exhaustive]`; 409 is no longer retried; path parameters are
  percent-encoded.
- **Breaking**: `YamlTool` values and errors come from `serde_norway`.

### Security

- `serde_norway` 0.9 replaces `serde_yml` 0.0.12, which with its `libyml`
  dependency is unsound and unmaintained
  ([RUSTSEC-2025-0068](https://rustsec.org/advisories/RUSTSEC-2025-0068),
  [RUSTSEC-2025-0067](https://rustsec.org/advisories/RUSTSEC-2025-0067)).

## [0.1.0]

Initial version.
