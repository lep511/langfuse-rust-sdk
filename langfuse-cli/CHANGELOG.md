# Changelog

## 0.3.2 (2026-12-23)

Updated to `langfuse-rust-sdk` 0.15.1 (the OpenAPI spec served by Langfuse
Cloud on 2026-12-23), from 0.14.0. Operation count: 144, 29 of them unstable,
up from 134 (22 unstable). The official CLI's newest contract (Langfuse
4.98.0) does not have the 10 new operations yet; their names come from its
naming rules (`src/contracts/naming.ts`) applied to this spec.

- **New:** the organization's audit log export (organization-scoped key):
  `organizations get-audit-log-export`, `upsert-audit-log-export` (the field
  flags of `integrations upsert-blob-storage`, without `--project-id` and
  `--export-source`, and with `--export-field-groups audit_snapshots|
  audit_query_details`) and `delete-audit-log-export`. `audit-log-export
  <action>` is an alias.
- **New (unstable):** Topics writes:
  - `unstable-topic-facets create` (`--request-id`, `--name`, `--prompt`,
    `--description`, `--output-definition`, `--output-config`) and `update`
    (`--if-revision`, `--prompt`, `--output-definition`, `--output-config`).
  - `unstable-topic-maps create`, a union on `--kind`: `live` takes
    `--sampling`, `--enabled` and `--facet-ids`, `snapshot` takes
    `--window-from`, `--window-to`, `--facets` and `--summarize-limit` with
    `--summarize-selection random|latest`; both take `--request-id`, `--name`
    and `--filter` (`--filter '[]'` matches every trace).
  - `unstable-topic-maps update` (`--if-revision`, `--name`, `--filter`,
    `--sampling`, `--enabled`, `--facet-ids`), `delete` (`--if-revision` and
    `--confirm`) and `create-refresh` (`--request-id`, a manual refresh of a
    live map).
  - `unstable-topic-map-previews create`: matching and sampled trace counts of
    a map before saving it (`--window-from`, `--window-to`, `--filter`,
    `--sampling`, `--sample-limit`, `--facets`).
  - `unstable-topic-maps get --refresh-request-id`: the attempts of a manual
    refresh.
  - Aliases, from the official naming: `unstable-topics create` and `update`
    (facets), `unstable-topics delete` and `create-refresh` (maps).
- **New:** `organizations list-memberships --email` (case-insensitive) and
  `projects create-api-key --role ADMIN|MEMBER|VIEWER|APPLICATION|SCORES_INGEST`
  (rejected unless the deployment enables role selection). The API key tables
  of `projects list-api-keys` and `organizations list-api-keys` show `role`.
- Dashboard widget chart configs accept `thresholds` and `yScale` (`linear`
  or `log`) in `--chart-config` and in `--body-json`; the help names them.
- Fixed: the README's operation count (it said 120).

## 0.3.1 (2026-12-08)

Updated to `langfuse-rust-sdk` 0.14.0 (the OpenAPI spec served by Langfuse
Cloud on the evening of 2026-12-08), from 0.13.0.

- **New:** trace evaluation rules. `evaluation-rules create --target
  observation|trace` (`observation` when omitted; the target cannot be
  changed later, so `update` has no `--target`). A trace rule evaluates the
  messages of each matching trace through the `threads` variable-mapping
  source; the help of `create` says what trace rules accept.
- **New:** `evaluation-rules list --target
  observation|trace|legacy_trace|legacy_dataset`. Its table shows each rule's
  `target`.
- Operation count unchanged: 134, 22 of them unstable.

## 0.3.0 (2026-12-08)

Updated to `langfuse-rust-sdk` 0.13.0 (OpenAPI spec of 2026-12-08), from
0.11.4. Command names follow the official CLI's naming applied to this spec.

First release on crates.io: `cargo install langfuse-rust-cli`.

- **New:** organization model definitions (organization-scoped key):
  `organizations list-models` (`--scope ORGANIZATION|LANGFUSE|ALL`,
  `--search`, `--all`), `organizations upsert`, `organizations get-model` and
  `organizations delete-model`; `organization-models <action>` is an alias.
- **New:** SCIM groups: `scim list-groups`, `create-group`, `get-group`,
  `replace-group`, `update-group` (PatchOp) and `delete-group`, with
  `--excluded-attributes`; SCIM users: `scim replace-user` (membership and
  role) and `scim update-user` (PatchOp).
- **New:** `models list --scope PROJECT|ORGANIZATION|LANGFUSE`. Its table
  shows `scope` instead of the deprecated `isLangfuseManaged`.
- **New (unstable):** `unstable-topic-maps list` (`--kind`, `--name`,
  `--enabled`, `--status`, `--filter`) and `unstable-topic-maps get`. The
  Topics lists and `unstable-topics get` take `--map-id`, `--map-name` and
  `--map-kind`; the topic, summary and assignment lists `--facet-id` and
  `--facet-name`; the summary and assignment lists `--topic-stable-id`,
  `--topic-name` and `--trace-id`, plus `--state` and `--assignment-status`
  (summaries) or `--status` (assignments); `unstable-topic-facets list`
  takes `--name` and `--active`. Topics is in public beta.
- **Breaking:** `prompts list` is the v3 list (`GET /api/public/v3/prompts`,
  cursor pagination: `--cursor`, `--limit`, new `--version`), with each
  prompt's latest and production version. The deprecated v2 list
  (`GET /api/public/v2/prompts`, page pagination) is `prompts-v2 list`.
  `prompts-v2 <action>` stays an alias of the other `prompts` actions, and
  `prompts-v3 list` is an alias of `prompts list`.
- **Breaking (unstable):** `unstable-topic-rules list` and `get` are removed
  (the API removed the endpoints). `unstable-topics get` takes the topic's
  stable ID (`GET /api/public/unstable/topics/{topicStableId}`).
- **Breaking (unstable):** `unstable-billable-units get` is now
  `unstable-organizations list-billable-units`, the official name, with the
  alias `unstable-billable-units list-billable-units`.
- **Fixed:** a 204 response without a body is a success even where the spec
  declares a JSON one. `scim delete-user`, and `scim update-user` when it
  removes the user, failed with exit 7 although the server had done it.
- **Fixed:** default table columns of the Topics lists that named missing
  fields: `stableId`, `facet.name`, `mapName` and `topic.name` replace `id`,
  `facetName`, `ruleId` and `topicName`, and the facets show `version`
  instead of `updatedAt`.
- Operation count: 134 (was 121), 22 of them unstable.
- Dependencies: `serde_json` 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650,
  RUSTSEC-2026-0659).

## 0.2.1 (2026-11-24)

Updated to `langfuse-rust-sdk` 0.11.4 (OpenAPI spec of 2026-11-24).

- **New:** `unstable-billable-units get` — query an organization's billable
  units per UTC time bucket and project (unstable, organization-scoped key).
- **Changed:** `prompts update-version` — `--new-labels` is no longer
  required (was required unless `--body-json`/`--body-file`), and
  `--remove-labels` is now supported.
- Operation count: 121 (was 120).

## 0.2.0 (2026-11-12)

The result of an audit of how the CLI uses Rust
(`../docs/langfuse-cli-rust-audit.md`). Machine-readable output is unchanged,
byte for byte.

- **Pipes.** A reader that closes the pipe (`langfuse api … | head`) ends a
  printing command quietly with exit 0, and `--all` stops sending requests;
  `skills` commands finish their work. Before, `completions <shell> | head`
  panicked (exit 101) and `api schema --json | head` failed with exit 1.
- **Exit codes.** Only the documented ones (0–7): a panic is caught and
  becomes exit 1, and a write to stdout that fails for any reason other than
  a closed pipe (a full disk behind a redirection) is exit 1 with a message,
  for `skills` commands too.
- **Memory.** Responses are serialized straight to stdout and `--all` moves
  each page instead of copying it: about half the peak memory with `--all`,
  a quarter to a third less for one large response.
- **`api schema`** (without `--json`) no longer prints colour codes when its
  output is not a terminal; it follows `--color`.
- **Skills.**
  - Manifests are requested a few at a time; results keep their order.
  - A file whose name is not valid UTF-8 is an explicit error when
    publishing, instead of a "file not found".
  - The details of lockfile errors are worded differently (the
    `Cannot read <path>:` prefix and exit 6 are the same).
- **Completions.** The zsh and fish scripts complete file names for
  `--directory` and `--lockfile`.
- **Library (breaking).** The crate's public API is now `run`, `command`,
  `Io` and `Exit`; its modules are private. `Io` has a new `color_allowed`
  field and an `Io::stdio` constructor.
- **Checks.** A `[lints]` table (no `unsafe`, clippy lints for needless
  clones and lossy casts) and a CI workflow
  (`../.github/workflows/langfuse-cli.yml`).

## 0.1.0 (2026-11-11)

First version: a Rust port of the official Langfuse CLI (`@langfuse/cli`
1.3.1), built on `langfuse-rust-sdk` 0.11.3 and clap 4.6.

- **`langfuse api`.** All 120 operations of the API spec of 2026-11-11.
  - The 21 `/api/public/unstable/*` operations are behind the default
    `unstable` feature.
  - Command names and aliases are the official CLI's: the 4.71.0 golden plus
    the 4 new Topics operations.
  - Every command takes typed arguments, built into the SDK's query and
    request types.
  - Responses are printed unchanged.
  - Also: `--body-json` / `--body-file`, `--all` / `--max-items`, `--curl`,
    `--json`, `--output`, and `api schema --json`.
- **Output formats.** `--format table` (sized to the terminal) and
  `--format ndjson` (streamed with `--all`). JSON is coloured on terminals.
- **Requests.** Retries with backoff (`--max-retries`), and `--timeout`.
- **Exit codes.** The official CLI's (0–7).
- **`langfuse skills install|update|push`** with the official lockfile format,
  manifest validation, atomic installs and Git-aware publishing.
- **`langfuse get-skill`** and **`langfuse completions <shell>`**.
- **Prebuilt binaries** in `dist/`: static Linux x86_64 and ARM64 binaries,
  built by `scripts/build-dist.sh` (cargo-zigbuild), with `SHA256SUMS`.
- **`install.sh`**: `curl -fsSL https://raw.githubusercontent.com/lep511/langfuse-rust-sdk/main/langfuse-cli/install.sh | sh` installs the binary for the
  machine after checking its SHA-256.
- **`api traces` help** says that reading traces is deprecated (the trace read
  endpoints leave Langfuse Cloud on 2026-11-16). It shows the equivalent
  `observations list` commands and links the migration guide; `delete` and
  `delete-many` are unchanged.
