# Langfuse Rust SDK

## Workspace scope

Use these instructions for the SDK workspace. The SDK implements every operation in `api/openapi.yml` using async `reqwest` and `tokio`. Use Rust 1.99+ and edition 2024.

- The root crate contains the SDK. The workspace also includes `macros/` (`langfuse-rust-sdk-macros`, which provides `#[observe]`) and the unpublished `integration-tests/` crate.
- Treat `langfuse-cli/` as a standalone crate. Consult its own local instructions when working there. It has its own `Cargo.lock` and depends on the SDK release from crates.io. The workspace commands below do not build it.

| Capability | Required feature |
| --- | --- |
| Public operations under `/api/public/unstable/*` | `unstable` |
| Blocking client | `blocking` |
| OpenTelemetry tracing and `run_experiment` | `otel` |
| Observation macro, tracing layer, OpenAI or Bedrock integration | Enable the corresponding feature (`macros`, `tracing-layer`, `openai` or `bedrock`). Each builds on `otel`. |
| Batch evaluation and AI Gateway | None |

## Build and verification

Run commands from the workspace root. During development, use the default test suite or enable the feature under test.

```bash
# Default suite without optional features
cargo test

# One feature-gated test file
cargo test --features otel --test otel_tests

# Dedicated rig and AWS SDK integration tests
cargo test -p langfuse-rust-sdk-integration-tests --all-features

# Before committing, cover all features, including trybuild UI tests
cargo test --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

Always use the full Clippy command above, even when a tool suggests plain `cargo clippy`. The shorter command misses tests, examples and feature-gated modules.

- Check the first line of a gated test file for `#![cfg(feature = "...")]`. Without that feature, Cargo builds the file and runs zero tests. In `tests/gateway_tests.rs`, only some modules require `otel` or `openai`.
- Each feature combination builds separate test and example binaries. Use `cargo clean-own` to clear workspace builds while keeping dependencies. See `docs/build-footprint.md`.
- The `dev` profile omits debug information. Set `CARGO_PROFILE_DEV_DEBUG=line-tables-only` for line numbers in backtraces.

### Maintenance commands

Run these only for the corresponding task.

```bash
# Regenerate the blocking client after changing a public API client method
python3 scripts/generate_blocking.py

# Refresh tests/ui/observe/*.stderr after intentional diagnostic changes
TRYBUILD=overwrite cargo test --features macros --test observe_ui_tests

# Compare the local spec with Langfuse Cloud without updating files
python3 scripts/update_openapi.py --dry-run
```

## Adding or changing an API operation

Follow `api/openapi.yml` for the operation's path, parameters and response. For a new resource, complete all applicable steps.

1. Define models in `src/models/` and the client in `src/api/`. Keep query parameter structs next to the client. Register both modules in their respective `mod.rs` files.
2. Add the field and its initialization to `LangfuseClient` in `src/lib.rs`. Include the field in `client_with_custom_config` in `tests/config_tests.rs`.
3. Start paths with `/api/public/`. Pass every interpolated path parameter through `encode_path_segment` so `folder/name` becomes `folder%2Fname`.
4. Match the HTTP helper to the response. Use a JSON helper for JSON bodies and a no-content helper for 204. JSON helpers deserialize every 2xx body.
5. For every list method returning `Paginated` or `CursorPaginated`, add a `<method>_pages` companion taking params by value. Use the matching pair below and add the route to the wiring tests in `tests/pagination_tests.rs`.
6. Add HTTP tests in `tests/api_<resource>_tests.rs` and enum serde tests in `tests/serde_new_resources_tests.rs` or `tests/serde_unstable_tests.rs`. Gate unstable sub-clients and their test files with `unstable`.
7. After adding or changing any public API client method, run `python3 scripts/generate_blocking.py`. Never edit `src/blocking/api.rs` by hand. The tests in `tests/blocking_tests.rs` detect missing wrappers.

| Result | Pagination helper | Parameter implementation |
| --- | --- | --- |
| `Paginated` | `paginate_pages` | `impl_page_query!` |
| `CursorPaginated` | `paginate_cursor` | `impl_cursor_query!` |

## Models and public interfaces

- Derive `Deserialize` for responses and apply `#[serde(rename_all = "camelCase")]`. Use `Option` for every nullable or non-required field.
- Derive `Serialize` for requests and use `#[serde(skip_serializing_if = "Option::is_none")]` on optional fields. When many fields are optional, provide `new(required...)` so callers can use `..Struct::new(..)`.
- Use `wire_enum!` for response enums to provide `#[non_exhaustive]` and an `Unknown` variant. Use plain `Serialize` enums for request-only values. Keep tagged unions with `#[serde(tag = "...")]` strict.
- Add explicit serde renames for wire names that camel case cannot produce, including `baseURL`, `row_limit` and filter operators containing spaces.
- For JSON in query parameters, such as `filter` or metrics `query`, use a `String` or serialize a typed value with `serde_json::to_string`.

Keep these public option structs `#[non_exhaustive]` with public fields. Add a `with_<field>` builder for every field, including each new one.

- `GetPromptOptions`, `GetDatasetOptions`, `ScoreQueueOptions`, `RequestOptions`
- `TracingOptions`, `PropagatedAttributes`, `ExperimentOptions`, `BatchEvaluationOptions`

Outside the crate, including tests, examples, the README and doc tests, construct these types with their constructor or `Default::default()`, then call `with_*(..)`. Apply the same construction pattern to `Evaluation`, `EvaluatorInput` and `LocalExperimentItem`.

## Runtime behavior to preserve

### HTTP, retries and prompt caching

In `src/http.rs`, keep the trailing slash on the base URL and join paths relative to it to preserve any base path prefix. Resolve settings in the following order.

| Setting | Highest to lowest priority |
| --- | --- |
| Headers | View (`with_options`) → per-call `CallOptions` → defaults |
| Timeout and retries | Crate-private `CallOptions` → view → `CallOptions::default_timeout` → client |

In `src/retry.rs`, treat POST and PATCH as non-idempotent unless `CallOptions::idempotent` overrides that behavior, as it does for OTLP ingestion and the score queue. Retry non-idempotent requests only on 408, 429, 503 or connection failures. Never retry 409.

Invalidate the prompt cache by name whenever a method changes a prompt. Follow `create`, `delete*` and `prompt_versions.update`.

### Tracing and observation macros

- In `src/otel/`, buffer `Observation` attributes and write them once at `end`. The OpenTelemetry SDK's `set_attribute` appends duplicates, and the SDK limits attributes per span.
- In `flush` and `shutdown`, export spans before flushing the client. Exporting queues media uploads.
- Preserve the exporter order. Deduplicate attributes → `upload_media` → `mask_otel_spans` → export.
- Never put experiment attributes or `skills_available` in baggage.
- Keep the `#[observe]` proc-macro in `macros/src/lib.rs` compatible with its hidden runtime in `src/otel/observe.rs` (`otel::__observe`). This coupling requires both published crates to share a version.

### Experiments, batch evaluation and Python compatibility

Route every task, evaluator and mapper call through `catch_panic` in `src/experiment.rs` so a panic becomes an item or evaluator failure.

Preserve Python SDK behavior in these ports.

| Rust code | Python reference |
| --- | --- |
| `src/skills.rs` | `_client/skills.py` |
| `src/usage.rs` | `_parse_usage_model` and the cases in `test_parse_usage_model.py` |
| `src/openai.rs` | `langfuse/openai.py` |
| Experiment item IDs, `python_isoformat` and `python_float_repr` | `json.dumps`, `isoformat` and float `repr` |

### AI Gateway and YAML

- Keep the AI Gateway (`src/gateway.rs`) outside `api/openapi.yml` and the blocking client. Gateway keys cannot call the public API.
- Preserve the gateway's separate `reqwest::Client` and retry loop. Only GET is idempotent there. Parse SSE with the gateway's own parser over `Response::chunk` without enabling the `reqwest` `stream` feature.
- Use `serde_norway` for `YamlTool` in `src/tools/`. Avoid `serde_yml` due to RUSTSEC-2025-0068.

## Testing

Keep tests offline. Use local mocks for all HTTP traffic.

- Use `wiremock` and the helpers in `tests/common/mod.rs` for HTTP behavior in `tests/api_<resource>_tests.rs`.
- Test configuration inside the crate through `from_lookup`. Never mutate the process environment.
- Give test tracers a one-hour `flush_interval`, flush explicitly and parse the OTLP/JSON posted to `/api/public/otel/v1/traces`. Only the existing global-tracer test in `tests/observe_tests.rs` may touch the global tracer.
- For timing tests, use short TTLs, delayed mocks and polling with bounded waits.
- Put tests requiring rig, `aws-config` or the AWS SDK HTTP client in `integration-tests/`. Its feature names mirror the main crate's. Keep these dependencies out of the main crate's `[dev-dependencies]` because every `cargo test` compiles them and trybuild copies them into its project.
- Reuse `integration-tests/tests/support/` for the re-exported `tests/common` helpers and for `tracer` and `exported` to inspect spans sent to a fake Langfuse. Under `bedrock`, use its fake Bedrock responses, event-stream frames and `slow_bedrock` for streams that arrive over time.

## Examples and documentation

Examples call the real API using `ClientConfig::from_env()` and `.env`. Keep them separate from offline tests.

- Document what each example writes and how it cleans up in its doc comment. Declare `required-features` for feature-dependent examples.
- Give each example a section and an overview row in `examples/EXAMPLES.md`, plus a row in the README examples table.
- Use absolute links and tag code blocks as `sh` or `text` in `examples/EXAMPLES.md`. It also supplies the body of the `cfg(doc)` module `examples`, where untagged blocks become doctests.

## Specification updates and releases

- Follow `API-UPDATE-CHECK.md`. Only `scripts/update_openapi.py` may write `api/openapi.yml` and `api/openapi-updates.txt`. Commit a new spec together with its implementation and keep `api/operation-coverage-audit.md` synchronized with one row per operation.
- Both published crates inherit `version` from `[workspace.package]` in the root `Cargo.toml`. When bumping it, update the exact `=x.y.z` pin for `langfuse-rust-sdk-macros` in `[workspace.dependencies]` at the same time. Publish the macro crate first.
- Record user-visible changes in `CHANGELOG.md`.
