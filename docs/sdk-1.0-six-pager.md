# Make the Langfuse Rust SDK safe to depend on: harden the API, prove it on live spec updates, then ship 1.0

**Document type:** Six-page narrative memo, draft for review
**Date:** 10 December 2026. Figures are as of this date unless marked otherwise.
**Intended audience:** The maintainer of `langfuse-rust-sdk` (solo, part-time), who must decide whether to spend the next cycle on API stability instead of features, and approve the 1.0 criteria, the scope of the guarantee and the design of request types.
**How to read the evidence:** *Measured* means read from a named source on the date above. *Estimate*
means calculated from measured data, with the method in the appendix. *Assumption* means believed but not
verified; every assumption is listed in the appendix.

---

## 1. Introduction

`langfuse-rust-sdk` is a Rust client for Langfuse, an observability platform for applications built on large language models. In one month it went from nothing to covering all 134 operations of the Langfuse public API, with tracing, prompt caching, experiments and three integrations, and 751 tests pass. What it does not offer yet is what a team needs before depending on a crate in production: a promise that `cargo update` will not break the build. The crate published 23 versions between 9 November and 8 December 2026. Each of the four Langfuse spec updates since 24 November that added anything produced a breaking release. One of them, 0.11.4, broke code in a patch release, which Cargo installs automatically for everyone on `0.11`.

The breaks are not random. Since 24 November there have been 13 breaking changes to the stable API, and 10 of them come from four causes that can each be fixed once: exhaustive public structs, list methods that share a generic parameter type, exhaustive unions and enums, and a pre-1.0 dependency (`reqwest`) in the public API. The project has already shown that the fix works. Since 0.6.0 made the option structs non-exhaustive, they have gained fields without a break.

The time to act is now, for two reasons. No measurable user depends on the crate yet: it has 269 downloads, about the floor that automated mirrors produce, and one dependent, the maintainer's own CLI. A last round of breaks costs almost nothing today, and it will cost more with each adopter. And no Langfuse crate for Rust has reached 1.0. The three most downloaded ones each published 4 to 13 versions in the last month, and Langfuse's SDK page sends Rust users to plain OpenTelemetry.

The memo proposes three priorities, in order:

1. A release gate in CI that classifies every release with `cargo-semver-checks`.
2. One hardening release, 0.15.0, that makes spec additions non-breaking.
3. A trial of three consecutive spec updates without a break, followed by 1.0.0, targeted for 14 May 2027.

It asks for five decisions (Section 6). The first is due by 14 December: commit to a 1.0 that ships when its criteria are met, and hold features that do not come from the spec until then.

## 2. Goals

The criteria are firm; the dates move with the hours available (Assumption A1) and with Langfuse's spec cadence (A3).

**Business outcomes.** Each row reads *metric today → target → date*.

| Goal | Today → Target → Date | How we will measure it | Why it matters |
|---|---|---|---|
| G1. Upgrading across a spec update needs no code change | 0 of the last 4 additive spec updates shipped compatible (Measured) → 3 in a row compatible on the stable surface → 14 May 2027 | `cargo-semver-checks` in CI against the previous release, without `unstable`; the CLI and the two Rust labs build after a version-only bump | Users can depend on `^1` and get new coverage through `cargo update`. It is the precondition for adoption |
| G2. Coverage keeps pace during the hardening | 8 to 29 min from spec to release for small updates, 3 d 14 h for the large one (Measured) → median of 2 days or less → monthly from January 2027 | Spec log against crates.io publish times; hours per release, logged from January (unknown today) | Full coverage is what sets the crate apart |
| G3. First external adopters | 0 external dependents, stars or issues; 269 downloads (Measured) → at least 1 external dependent crate, or 1 issue or PR from an outside user → 14 Nov 2027 | crates.io reverse dependencies and GitHub, monthly | Tests whether stability is what adoption lacked; if missed, see D5 |

**Implementation milestones.**

| Milestone | Today → Target → Date |
|---|---|
| M1. Release gate in CI | no CI on the SDK → passing on `main` → 31 Dec 2026 |
| M2. `STABILITY.md`: scope, minimum Rust version (MSRV), deprecation, upstream breaks | none → published → 15 Jan 2027 |
| M3. Hardening release 0.15.0, with the CLI and labs migrated | 0 of 245 data structs, 21 unions and 21 request enums non-exhaustive → all of them → 12 Mar 2027 |
| M4. Trial: consecutive compatible additive spec updates | 0 → 3 → early April 2027 at the earliest |
| M5. 1.0.0 on crates.io | 0.14.1 → 1.0.0 → 14 May 2027, or two weeks after M4 |

## 3. Tenets

1. **Compiling user code beats spec freshness.** If a spec change can only be implemented by breaking the stable API, ship the additive part now (a new method or type, a deprecation) and keep the break for the next major version. One exception: if the server has already broken an item at runtime, its fix may change the item's type in a minor release, with a CHANGELOG note. That happened when `scim.patch_user` started receiving 204 responses.
2. **The gate classifies the release, not the author.** `cargo-semver-checks`, run against the last published version, decides whether a release is a patch, a minor or a major. Overriding it takes a written reason in the CHANGELOG. This settles the kind of call that went wrong in 0.11.4.
3. **Promise only what the crate owns.** The guarantee covers the types and behaviour the SDK defines. Three groups sit outside it, and their documentation says so:
   - items that expose a pre-1.0 dependency: `reqwest` client injection, the OpenTelemetry interop hooks, `async-openai` and `tracing-opentelemetry`;
   - everything behind `unstable`;
   - the AI Gateway client, while Langfuse calls the gateway beta.

   A convenience that needs a pre-1.0 type goes outside the guarantee; the dependency's churn does not come inside.
4. **Additive by construction, even at the cost of struct literals.** Every public data struct is `#[non_exhaustive]`, with a constructor for its required fields and a `with_*` setter for each optional one. Every union and enum is `#[non_exhaustive]`, and unions still parse strictly. Every operation with query parameters has its own parameter struct.
5. **Spec coverage first, then hardening, then features.** Until 1.0, hours go first to new spec operations, which are additive and fulfil the crate's promise of full coverage. Next come the gate and the hardening. New integrations, CLI commands and labs wait.

## 4. State of the Business

**What exists.** The crate implements all 134 operations of its spec, 22 of them unstable and behind a feature (Measured, `api/operation-coverage-audit.md`). On 10 December, `cargo test --all-features` ran 751 tests with no failures and 3 ignored (Measured). One person maintains it part-time: the 77 commits fall on 8 distinct days since 9 November (Measured, git).

**Release record.** 23 versions reached crates.io in 30 days. Twelve of them start a new minor version, which Cargo treats as breaking for a 0.x crate, and the CHANGELOG declares breaks in eight releases (Measured). The early breaks, from 0.2.0 to 0.10.0 on 9 and 10 November, were the SDK correcting its own types and design against the real API. Since 24 November, 12 of the 13 breaks to the stable surface came from Langfuse spec updates, and one came from a dependency (Appendix C and D). The manual process also left gaps: one CHANGELOG version was never published, one published version has no entry, and five have no git tag.

**The upstream.** The spec grew from 120 to 134 operations between 11 November and 8 December. The 4 December update alone added 16 operations, 26 parameters and 54 schemas (Measured, `api/openapi-updates.txt`), and, going by a third-party crate's label, the server moved from 4.78.0 to 4.94.0 in four weeks (Appendix A).

**The public surface.** None of the 245 public data structs in `src/models` and `src/api` is `#[non_exhaustive]`: 133 response structs, 96 request and parameter structs, and 16 used in both directions. Nor are the 21 tagged or untagged unions or the 21 request-only enums (Measured, by scanning the source; Appendix E). Three of the 31 list methods take the shared `PageParams` or `CursorParams`. Five pre-1.0 dependencies appear in public signatures: `reqwest` 0.13, `opentelemetry` 0.33 (re-exported, and in at least 12 signatures), `async-openai` 0.43, `tracing-opentelemetry` 0.34, and `serde_norway` 0.9, used by `YamlTool`, a utility unrelated to Langfuse. Already non-exhaustive: the 26 `wire_enum!` response enums, the eight option structs, `LangfuseError` and `LangfuseClient`.

**Process.** The repository's only CI workflow checks `langfuse-cli/`, and nothing runs when the SDK changes (Measured). `PUBLISHING.md` runs fewer checks than CLAUDE.md asks for before a commit, and its versioning table covers only versions after 1.0. The manifest declares no `rust-version`, so crates.io shows no MSRV for any version. No semver checking tool has ever been run.

**Customers and competition.** The 269 downloads, 2 to 21 per version, look like mirrors rather than users (Assumption A2; Appendix A). The only reverse dependency is the maintainer's CLI, and the GitHub repository has 0 stars, forks, issues and pull requests (Measured). Rust users have two alternatives. Three genai-rs crates have 22,831 to 36,347 downloads each; all are below 1.0 and published 4 to 13 versions since 10 November. The other is plain OpenTelemetry Rust, which Langfuse's SDK page recommends (Measured, crates.io and langfuse.com). Langfuse's official SDKs are at Python v5 and JS/TS v6, and Python v5 arrived with the v4 platform (`docs/langfuse-v4-compliance.md`).

**Where visibility is missing.** Four things are unknown:

- whether anyone outside this repository uses the crate;
- what users of the competing crates need;
- how many hours a release costs, because none are logged;
- how many breaks `cargo-semver-checks` would report.

## 5. Lessons Learned

**What worked: designing for change where we chose to.** Version 0.2.0 made the response enums non-exhaustive, with an `Unknown` variant, and the values the 4 December spec added to them broke nobody. Version 0.6.0 took one deliberate break to make the option structs non-exhaustive with builders, and 0.9.0 then added five fields to `TracingOptions` without a break. The `unstable` feature kept three of the breaks in 0.12.0 away from anyone who had not opted in. Breaking once to make later additions safe works. It was simply never applied to data structs, unions and request enums.

**What failed, and the wrong assumptions behind it.**

- **"Tagged unions stay strict" and "request-only enums are plain enums."** Both rules mixed up two properties. Strict parsing is right; exhaustive matching is wrong. When the spec added `DecisionModel`, every `match` on those unions broke (0.12.0). The two values that 0.14.0 added to request enums were breaks that nobody declared. `#[non_exhaustive]` changes matching, not serialization.
- **"A list endpoint takes a page and a limit."** This assumption failed twice on 8 December, when `models.list` and `evaluation_rules.list` changed signature for a new filter.
- **Classifying releases by hand.** It failed where Cargo amplifies the damage. Patch 0.11.4 changed one field's type and added another field, and Cargo delivers patches to everyone on `0.11`. Version 0.13.0 listed new `ScimUser` fields under "Added", while 0.14.0 called the same change to `EvaluationRule` "Breaking". The entries are careful, but no tool checks them.

**What surprised us.** Fast releases did not help consumers. The CLI released 0.3.0 and 0.3.1 48 minutes apart, and `infinity-project` still pins 0.11.3, three breaking versions behind. The convention meant to soften breaks, writing `..Default::default()` in struct literals, was not followed even by our own CLI: 49 of its 50 literals of SDK types are written out in full (Measured).

**What changes next cycle.** A tool classifies every release (tenet 2). The types are designed for additive change (tenet 4). 1.0 waits until the design has survived real spec updates (Priority 3).

## 6. Strategic Priorities

The order follows dependency and leverage. Priority 1 is the cheapest, and it makes the other two measurable. Priority 2 removes the causes of 10 of the last 13 breaks. Priority 3 turns the result into a public promise.

### Priority 1: Put a release gate in CI that classifies every release

**Objective, problem, and why it matters.** The objective is that no release reaches crates.io with an undeclared break (G1). Today no CI runs on the SDK, and releases are classified by hand, which failed in 0.11.4, 0.13.0 and 0.14.0. Without a gate, neither the effect of Priority 2 nor the trial in Priority 3 can be counted.

**Approach.** Add `.github/workflows/sdk.yml`, adapted from `langfuse-cli.yml`, with these jobs:

- fmt and the clippy command of CLAUDE.md;
- the tests with and without `--all-features`, plus the integration tests;
- `cargo doc` with `-D warnings`;
- a Rust 1.99 build, after declaring `rust-version`;
- `cargo-semver-checks` against the latest crates.io release, with every feature except `unstable`.

Before trusting the gate, run it on 0.11.3 → 0.11.4 and 0.12.0 → 0.13.0, where the right answer is known. Start an hours log per release, point `PUBLISHING.md` at the gate, and tag the five untagged versions.

**Alternatives and trade-offs.** A manual checklist is what already failed. Diffs from `cargo public-api` need nightly Rust and still need a person to judge them. Waiting until 1.0 would leave the trial nothing to count. `cargo-semver-checks` gives a machine verdict on stable Rust. The cost is that it misses behaviour changes and some type-level breaks, and it may lag behind the newest rustdoc JSON format (A5).

| Resources | Dependencies | Milestones | Success metrics | Risks and mitigation | Owner |
|---|---|---|---|---|---|
| About 2 working days (Estimate, Appendix E); free Actions minutes (A4) | None; the CLI workflow is the template | Gate passing and known-answer runs done by 31 Dec 2026; `PUBLISHING.md` updated by 15 Jan 2027 | The known-answer runs flag 0.11.4 and 0.13.0; zero undeclared breaks from 0.15.0 on | Slow builds with every feature and aws-lc: `rust-cache`. False alarms from `unstable`: excluded. Tool lag: pin its version, and fall back to a manual review noted in the CHANGELOG | The maintainer |

### Priority 2: Make additive spec changes non-breaking in one hardening release (0.15.0)

**Objective, problem, and why it matters.** Every spec change that only adds something should ship as a compatible release (G1). That covers a new operation, an optional field or parameter, an enum value and a union variant. Today, most of the surface breaks when the spec grows (Section 4). With no external users to migrate, one deliberate break with a migration guide costs less than four breaking releases in two weeks.

**Approach.** One release, 0.15.0, with a migration guide in the CHANGELOG:

1. **Response and two-way structs (149).** Mark them `#[non_exhaustive]` and derive `Default` where the fields allow it, so that tests can build them by assignment or from JSON.
2. **Request and parameter structs (96).** Mark them `#[non_exhaustive]` and give each a `new(required…)` constructor and a `with_<field>` setter for each optional field. CLAUDE.md already prescribes this pattern for option structs. A declarative macro like `wire_enum!` generates it.
3. **Unions and enums.** Mark the 21 unions and the 21 exhaustive request-only enums `#[non_exhaustive]`; unions still parse strictly.
4. **Parameter structs.** Give the three list methods that use shared types their own parameter structs. When the spec adds a parameter to a method that has none, add a `<method>_with(params)` method.
5. **Dependencies.** Wrap `reqwest::Error` in an SDK-owned `TransportError`. Keep `http_client` and the OpenTelemetry hooks, documented as outside the guarantee. Decide whether `YamlTool` stays (D3).
6. **Migration.** Migrate the SDK's tests, examples and README, the CLI and the two labs: about 285 literal sites, which also prove the guide.

**Alternatives and trade-offs.** A documented `..Default::default()` policy would keep struct literals working, and half of the repository's literals already follow it. It was rejected for three reasons. `cargo-semver-checks` reports every field addition, so tenet 2 would need a permanent exception. Only 35 of the 96 request structs derive `Default`. And our own CLI writes its literals in full. Splitting the crate into a generated layer and a stable ergonomic layer, as genai-rs does, isolates the churn but doubles the publishing work for one part-time maintainer. Spreading the work over several releases would make users migrate several times. The chosen design costs users their struct literals and costs us one large diff.

| Resources | Dependencies | Milestones | Success metrics | Risks and mitigation | Owner |
|---|---|---|---|---|---|
| 6 to 10 working days (Estimate, Appendix E) | Priority 1; decisions D2 and D3 | Macro and first resource by 29 Jan 2027; all resources by 26 Feb; 0.15.0, with the CLI and labs migrated, by 12 Mar (M3) | No exhaustive data struct, union or enum on the stable surface; the gate stays green on a synthetic new field, variant and parameter | The blocking generator and the `#[observe]` runtime depend on type shapes: the 751 tests and the trybuild UI tests catch regressions. A spec update mid-work: implement it in the new pattern (tenet 5) | The maintainer |

### Priority 3: Prove it on live spec updates, then publish 1.0 and make it findable

**Objective, problem, and why it matters.** Make the promise public only after evidence: three consecutive additive spec updates shipped compatible (G1), then 1.0.0 (M5), then a crate people can find (G3). A 1.0 declared on design alone risks a 2.0 within weeks, because the spec has recently changed every one to two weeks.

**Approach.** After 0.15.0, ship each spec update through the gate. Then bump the CLI, `strands-project` and `infinity-project` by version only; they must build and pass their tests. By 15 January, publish `STABILITY.md`. It covers:

- the scope of the guarantee (tenet 3);
- the MSRV: 1.99, raised only in a minor release, with notice;
- deprecation: deprecated items stay until the next major;
- the policy for upstream breaks (D4).

When the trial criterion is met, publish 1.0.0 with the API of the last 0.x release. Then state the guarantee in the README and propose a Rust entry on Langfuse's SDK page (Q4).

**Alternatives and trade-offs.** Declaring 1.0 right after 0.15.0 is faster, but an early 2.0 would hurt the promise more than the wait does. `1.0.0-rc` pre-releases would be tested only by our own consumers, because Cargo never selects a pre-release for a `^` requirement. Staying at 0.x like the competitors costs nothing, and it gives up the one difference that is ours to claim. The trade-off is that the date of 1.0 depends on a cadence we do not control. The fallback: if fewer than three additive updates arrive by 30 April, eight weeks without a break to the stable surface replace the count.

| Resources | Dependencies | Milestones | Success metrics | Risks and mitigation | Owner |
|---|---|---|---|---|---|
| Spec updates as today (cost unknown; logged from January), plus about 2 working days (Estimate) | Priority 2; Langfuse's cadence (A3); Langfuse's listing process (Q4) | `STABILITY.md` by 15 Jan 2027; trial met in early April at the earliest; 1.0.0 by 14 May; listing request by 31 May 2027 | G1 reaches 3; version-only bumps build; G3 met by 14 Nov 2027 | A Langfuse platform generation change forces a major: time 1.0 to it. Maintenance outgrows capacity: no maintenance branches, latest minor only | The maintainer |

### What we will not prioritize, and why

- **Features outside the spec,** such as integrations, CLI commands and labs, until 1.0. They enlarge what Priority 2 must harden.
- **Splitting the crate.** Only if a spec update still breaks the stable surface after 0.15.0.
- **Guaranteeing `unstable`.** Langfuse itself removed the topic-rules endpoints in its 4 December spec.
- **Maintenance branches and backports.** There is one part-time maintainer, so only the latest minor is supported.
- **Testing against older self-hosted servers.** New fields are already `Option`s. Revisit when a self-hosted user reports a problem.
- **A CLI 1.0, and any promotion.** The first is a separate decision; promotion comes after 1.0.

### Decisions requested and next steps

1. **D1, by 14 Dec 2026.** Commit to a 1.0 that ships when its criteria are met, and to the order in tenet 5. Recommendation: yes.
2. **D2, by 8 Jan 2027.** Request structs either `#[non_exhaustive]` with a constructor and `with_*` setters (recommended), or the `..Default::default()` policy.
3. **D3, by 8 Jan 2027.** The scope of the guarantee, and whether `YamlTool` leaves the crate.
   - In: the API clients and models, tracing, prompts, experiments, batch evaluation, `#[observe]`, `blocking` and `bedrock`.
   - Out: `unstable`, the beta AI Gateway client, `http_client`, the OpenTelemetry hooks and re-exports, `openai` and `tracing-layer`.
4. **D4, by 30 Apr 2027.** After 1.0, handle upstream breaks additively, with deprecations, and align majors with Langfuse's platform generations, as the Python SDK did (recommended), or release a major for every break.
5. **D5, now.** If G3 is missed on 14 Nov 2027, the crate moves to maintenance mode, with spec updates and fixes only. This gives the investment an exit rule.

Next steps after D1, in the week of 14 December:

- write `sdk.yml` and add `rust-version`;
- run `cargo-semver-checks` against 0.14.1 and on the two known-answer pairs;
- note the undeclared breaks in the CHANGELOG entries of 0.11.4, 0.13.0 and 0.14.0;
- draft `STABILITY.md`.

---

## Appendix

### A. Evidence register

| Figure in the memo | Value | Source | As of |
|---|---|---|---|
| Operations implemented | 134, of which 22 unstable | README, `API-UPDATE-CHECK.md`, `api/operation-coverage-audit.md` | 10 Dec 2026 |
| Test run | 751 passed, 0 failed, 3 ignored, 53 test binaries and doctest suites, 4 min 40 s wall clock | `cargo test --all-features --no-fail-fast` (main crate) | 10 Dec 2026 |
| Source size | 99 `.rs` files, 27,104 lines plus 1,661 generated lines in `src/blocking/api.rs` | `find src -name '*.rs' \| xargs cat \| wc -l` | 10 Dec 2026 |
| Commit activity | 77 commits, one author, on 8 distinct days (9 Nov to 9 Dec) | `git log` | 10 Dec 2026 |
| Versions published | 23, from 0.2.0 (9 Nov 17:20 UTC) to 0.14.1 (8 Dec 15:28 UTC) | crates.io API `/api/v1/crates/langfuse-rust-sdk` | 10 Dec 2026 |
| Published minor versions | 12 (0.2, 0.4 to 0.14) | crates.io API | 10 Dec 2026 |
| Releases declaring breaking changes | 8 (0.2.0, 0.3.0, 0.4.0, 0.6.0, 0.10.0, 0.12.0, 0.13.0, 0.14.0), plus undeclared ones in 0.11.4, 0.13.0 and 0.14.0 | `CHANGELOG.md` | 10 Dec 2026 |
| Release record gaps | 0.3.0 never published; 0.2.1 has no CHANGELOG entry; 0.2.0, 0.2.1, 0.2.2, 0.6.0 and 0.11.4 have no git tag | crates.io API, `CHANGELOG.md`, `git tag` | 10 Dec 2026 |
| Downloads | 269 in total, all within 90 days; 11 to 21 per version for the 18 versions of 9 to 11 Nov, 2 to 12 for the 5 later ones | crates.io API | 10 Dec 2026 |
| Reverse dependencies | 1: `langfuse-rust-cli` 0.3.1 (`^0.14.0`) | crates.io API `/reverse_dependencies` | 10 Dec 2026 |
| GitHub | public; 0 stars, 0 forks, 0 issues, 0 pull requests | `gh repo view` | 10 Dec 2026 |
| Spec updates | logged 11 Nov, 12 Nov (no difference), 24 Nov, 4 Dec, 8 Dec 11:39 and 8 Dec 12:34; operations 120 → 134 | `api/openapi-updates.txt` | 10 Dec 2026 |
| 4 Dec spec update | +16 operations, +26 parameters, +54 schemas | `api/openapi-updates.txt` | 4 Dec 2026 |
| Spec-to-release time | 29 min (0.11.4), 3 d 14 h (0.12.0), 11 min (0.13.0), 8 min (0.14.0) | `api/openapi-updates.txt` timestamps; crates.io publish times | 10 Dec 2026 |
| Langfuse Cloud version | 4.78.0 | `docs/langfuse-v4-compliance.md` (`/api/public/health`) | 10 Nov 2026 |
| Langfuse version of a third-party release | 4.94.0, in the label `0.27.0+langfuse.4.94.0.20261208` of `langfuse-client-base` | crates.io API | 8 Dec 2026 |
| Public data structs, not `#[non_exhaustive]` | 245 of 245: 133 response, 96 request and parameter, 16 two-way | source scan of `src/models` and `src/api` (Appendix E) | 10 Dec 2026 |
| Unions, not `#[non_exhaustive]` | 21 of 21 tagged or untagged enums | source scan | 10 Dec 2026 |
| Request-only enums, not `#[non_exhaustive]` | 21 in `src/models` (filter operators, metrics enums, `PromptVariableMappingSource`, `LlmAdapter`, ...) | source scan | 10 Dec 2026 |
| Non-exhaustive response enums | 26 `wire_enum!` enums, with `Unknown` | `src/models/macros.rs`, grep | 10 Dec 2026 |
| Request structs deriving `Default` | 35 of 96; 14 `new()` constructors in `src/models` | source scan | 10 Dec 2026 |
| List methods on shared parameters | 3 of 31 (`datasets.list`, `score_configs.list`, `unstable_dashboards.list`) | grep of `src/api` | 10 Dec 2026 |
| Pre-1.0 dependencies in the public API | `reqwest` 0.13, `opentelemetry`/`opentelemetry_sdk` 0.33 (at least 12 signatures), `async-openai` 0.43, `tracing-opentelemetry` 0.34, `serde_norway` 0.9 | `Cargo.toml`, grep of public signatures | 10 Dec 2026 |
| CI | 1 workflow, path-filtered to `langfuse-cli/**`; none for the SDK | `.github/workflows/` | 10 Dec 2026 |
| MSRV | no `rust-version` in the SDK manifest; unset on all 23 crates.io versions; CLAUDE.md says 1.99+ | `Cargo.toml`, crates.io API | 10 Dec 2026 |
| CLI struct literals of SDK types | 50 sites over 42 types; 1 site in `..T::new(..)` form, none in `..Default::default()` form | regex count in `langfuse-cli/src`, CLI's own types excluded | 10 Dec 2026 |
| SDK repository struct literals | about 231 sites in tests, examples and README; about 122 in `..Default::default()` or `..T::new(..)` form | regex count | 10 Dec 2026 |
| CLI upgrade diffs (`src` and `tests`) | to 0.11.4: +79/−14; to 0.13.0: +1,324/−124 (includes new commands); to 0.14.0: +145/−12 | `git show --stat` of c770b51, 54fc53d, 24b2507 | 10 Dec 2026 |
| CLI releases 0.3.0 and 0.3.1 | 48 minutes apart | commit times of 54fc53d and 24b2507 | 8 Dec 2026 |
| Lab pins | `infinity-project` 0.11.3, `strands-project` 0.14.1 | `labs/*/Cargo.toml` | 10 Dec 2026 |
| Competing crates | see Appendix F | crates.io API | 10 Dec 2026 |
| Langfuse SDK page | official SDKs Python v5 and JS/TS v6; for other languages, the OTel endpoint, with OpenTelemetry Rust listed; no Langfuse Rust SDK listed | langfuse.com/docs/observability/sdk/overview (summarized by a fetch tool) | 10 Dec 2026 |

### B. Assumptions and unresolved questions

**Assumptions**

- A1. The maintainer has about one working day a week for the crate. The dates in Section 2 rest on this. Verify with the hours log from January; more capacity moves the dates earlier, not the criteria.
- A2. The per-version download floor of about 11 comes from mirrors and crawlers, not users. Check it against the download history of a newly published, unannounced crate, or against crates.io's per-day version downloads.
- A3. Langfuse keeps changing its spec every one to two weeks, so three additive updates arrive within about eight weeks of 0.15.0. Recent history: 4 updates that added surface in the 15 days from 24 Nov to 8 Dec, none in the 13 days before.
- A4. GitHub Actions minutes are free for this public repository.
- A5. `cargo-semver-checks` supports the rustdoc JSON of the toolchain in use (rustc 1.100.1). Verify when it is installed.
- A6. Users of a Rust Langfuse SDK value a stability promise enough to choose it. G3 tests this.

**Unresolved questions**

- Q1. How many hours did each recent spec update take? Only the maintainer can reconstruct this; the log starts in January.
- Q2. How many breaks does `cargo-semver-checks` report between 0.14.1 and the current tree, and on the two known-answer pairs? Answered by the first next step.
- Q3. Does a build-metadata label of the Langfuse version (as in `0.27.0+langfuse.4.94.0`) help users? Cargo ignores build metadata when resolving versions, so it would be documentation only.
- Q4. Does Langfuse list community SDKs on its SDK page, and through what process? Ask the Langfuse team or check its documentation repository.
- Q5. Does `cargo-semver-checks` let a project lower the level of specific lints, which the `..Default::default()` alternative of D2 would need? Check the tool's documentation if D2 leans that way.

### C. Breaking changes by release and cause

| Release | Date | Breaking items | Cause |
|---|---|---|---|
| 0.2.0 | 9 Nov | types corrected to match the spec and the real API (scores, prompts, deletes, projects, skills, models, observations, media, OTel models); response enums made non-exhaustive; 409 not retried; path encoding; `serde_norway` | The SDK's own correctness |
| 0.3.0 (unpublished) | 9 Nov | new fields on `OtelAnyValue` and `OtelSpan`; `ConfigBuilder::header` returns an error | SDK design: exhaustive structs |
| 0.4.0 | 9 Nov | `BasePrompt.is_fallback`; cache invalidation on writes | SDK design: exhaustive struct |
| 0.6.0 | 9 Nov | four option structs made `#[non_exhaustive]` | Deliberate one-time break to prevent later ones |
| 0.10.0 | 10 Nov | richer HTTP errors, `ClientError` variant, `RateLimited.message` | SDK design: error model |
| 0.11.4 (patch) | 24 Nov | `UpdatePromptVersionRequest.new_labels` became optional; new `remove_labels` field (not declared breaking) | Spec |
| 0.12.0 | 8 Dec | `DecisionModel` variant in three unions; `reqwest` 0.13; three `unstable` breaks | Spec; dependency |
| 0.13.0 | 8 Dec | `models.list` parameters; `scim.replace_user` and `scim.patch_user` return types; new `ScimUser` fields (not declared breaking) | Spec |
| 0.14.0 | 8 Dec | `evaluation_rules.list` parameters; `target` on `CreateEvaluationRuleRequest` and `EvaluationRule`; new variants of two exhaustive request enums (not declared breaking) | Spec |

### D. The 13 stable-surface breaks since 24 November, and whether Priority 2 prevents them

| # | Release | Break | Mechanism | Prevented by Priority 2? |
|---|---|---|---|---|
| 1 | 0.11.4 | `new_labels`: `Vec` → `Option<Vec>` | field type change | No (inherent) |
| 2 | 0.11.4 | `remove_labels` added | new field on exhaustive request struct | Yes |
| 3 | 0.12.0 | `DecisionModel` in `EvaluatorDefinition`, `CreateEvaluatorRequest`, `UpdateEvaluatorRequest` | new variant of exhaustive union | Yes |
| 4 | 0.12.0 | `reqwest` 0.12 → 0.13 | pre-1.0 dependency in public API | Yes (`TransportError`; `http_client` outside the guarantee) |
| 5 | 0.13.0 | `models.list(&ListModelsParams)` | new filter on shared parameter type | Yes |
| 6 | 0.13.0 | `ScimUser.display_name`, `active` | new fields on exhaustive response struct | Yes |
| 7 | 0.13.0 | `scim.replace_user` returns `ScimUser` | response schema changed upstream | No (inherent) |
| 8 | 0.13.0 | `scim.patch_user` returns `Option<ScimUser>` | server answers 204 | No (allowed in a minor by tenet 1's exception) |
| 9 | 0.14.0 | `evaluation_rules.list(&ListEvaluationRulesParams)` | new filter on shared parameter type | Yes |
| 10 | 0.14.0 | `CreateEvaluationRuleRequest.target` | new field on exhaustive request struct | Yes |
| 11 | 0.14.0 | `EvaluationRule.target` | new field on exhaustive response struct | Yes |
| 12 | 0.14.0 | `PromptVariableMappingSource::Threads` | new variant of exhaustive request enum | Yes |
| 13 | 0.14.0 | `StringFilterOperator::IsNotEmpty` | new variant of exhaustive request enum | Yes |

10 of 13 are prevented. Of the remaining 3, item 8 fits tenet 1's exception, and items 1 and 7 would need a major release or an additive alternative (a new method, with the old one deprecated).

### E. Public surface and the hardening worklist

The scan read every `pub struct` and `pub enum` in `src/`, excluding the generated `src/blocking/api.rs`. It classified each item by its derives (`Serialize` only = request, `Deserialize` only = response) and looked for `#[non_exhaustive]` among its attributes. It found 348 public structs. In `src/models`: 130 response, 65 request, 16 two-way. In `src/api`: 3 response and 31 request or parameter structs. None of them is non-exhaustive. Of the 72 hand-written public enums, 17 are non-exhaustive. The 21 tagged or untagged unions are not, and neither are 21 request-only enums in `src/models`. The 26 `wire_enum!` enums are generated as non-exhaustive.

The pre-1.0 dependency exposure:

- `reqwest`: `ConfigBuilder::http_client`, `GatewayClientBuilder::http_client` and `LangfuseError::Transport`.
- `opentelemetry` 0.33: re-exports of `opentelemetry` and `opentelemetry_sdk`; `SpanData` in `ExportFilter` and in five span predicates; `SpanExporter` in `SharedSpanExporter::new`; `SdkTracerProvider` in `provider()`; `ContextGuard` in `attach()` and `enter()`; `OpenTelemetryLayer<S, SdkTracer>` returned by `tracing_layer`.
- `serde_norway`: `YamlTool`'s `Value` and `YamlError::Parse`.

**Effort estimate for Priority 2** (Estimate). Items 1 to 6 add up to 40 to 70 hours, about 6 to 10 working days of seven hours:

1. About 287 attributes (245 structs, 21 unions and 21 enums), mostly scripted: half a day.
2. A builder macro: about one day. Applying it to 96 request structs, each needing its required fields read from the spec, at about 3 minutes each: about 5 hours.
3. `Default` on response structs: half a day.
4. About 285 literal sites to migrate (231 in the repository, 50 in the CLI, 3 in the labs), at 2 to 5 minutes each: 10 to 24 hours.
5. The 3 parameter structs, `TransportError` and the `YamlTool` decision: half a day to a day.
6. CHANGELOG migration guide, regenerated blocking client and review: one day.

**Effort estimate for Priority 1** (Estimate). About 2 working days:

- the workflow, adapted from the 56-line CLI workflow;
- installing `cargo-semver-checks` and the two runs on known-answer releases;
- `rust-version` and the MSRV job;
- `PUBLISHING.md` and tags.

### F. Langfuse crates on crates.io

| Crate | Downloads (last 90 days) | Versions (since 10 Nov) | Latest | Share on its most-downloaded version |
|---|---|---|---|---|
| `langfuse-client-base` (genai-rs) | 36,347 (16,517) | 43 (12) | 0.27.0+langfuse.4.94.0.20261208 | 17,058 on 0.7.1 (47%) |
| `langfuse-ergonomic` (genai-rs) | 23,004 (9,931) | 32 (13) | 0.17.2 | 15,365 on 0.6.3 (67%) |
| `opentelemetry-langfuse` (genai-rs) | 22,831 (8,217) | 16 (4) | 0.7.7 | 18,223 on 0.6.1 (80%) |
| `langfuse-rust-sdk` (this crate) | 269 (269) | 23 (15) | 0.14.1 | 21 on 0.11.3 (8%) |

None of the Langfuse crates among the top 50 crates.io results for "langfuse" has reached 1.0.

### G. Timeline

| Date | Event |
|---|---|
| 14 Dec 2026 | D1 decided; Priority 1 starts |
| 31 Dec 2026 | M1: gate passing on `main`, known-answer runs done |
| 8 Jan 2027 | D2 and D3 decided |
| 15 Jan 2027 | M2: `STABILITY.md` published; `PUBLISHING.md` updated |
| 29 Jan 2027 | Builder macro and first resource converted |
| 26 Feb 2027 | All resources converted |
| 12 Mar 2027 | M3: 0.15.0 published; CLI and labs migrated |
| Early April 2027 at the earliest | M4: third consecutive compatible additive spec update |
| 30 Apr 2027 | D4 decided; fallback trial criterion applies if fewer than 3 updates have arrived |
| 14 May 2027 | M5: 1.0.0 |
| 31 May 2027 | Request to Langfuse for a Rust listing |
| 14 Nov 2027 | G3 checkpoint and D5 |