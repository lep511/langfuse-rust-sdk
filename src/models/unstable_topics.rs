//! Topics (unstable API in public beta, feature `unstable`).

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::evaluation_common::EvaluationRuleReadFilter;
use super::evaluation_rules::EvaluationRuleFilter;
use crate::pagination::PageMeta;

/// Sort order of `GET /api/public/unstable/topics` (default `traceCount.desc`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum TopicsOrderBy {
    #[serde(rename = "traceCount.desc")]
    TraceCountDesc,
    #[serde(rename = "traceCount.asc")]
    TraceCountAsc,
    #[serde(rename = "name.asc")]
    NameAsc,
    #[serde(rename = "name.desc")]
    NameDesc,
}

/// Sort order of summaries and assignments (default `timestamp.desc`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum TopicResultsOrderBy {
    #[serde(rename = "timestamp.desc")]
    TimestampDesc,
    #[serde(rename = "timestamp.asc")]
    TimestampAsc,
}

wire_enum!(TopicSummaryState, "snake_case", {
    Complete,
    NotApplicable,
    InsufficientInput,
    EmptyInput,
    InputTooLarge,
});

wire_enum!(
    /// Kind of a topic map: continuous (`live_<id>`) or a one-off analysis
    /// (`snapshot_<id>`).
    TopicMapKind, "lowercase", {
    Live,
    Snapshot,
});

wire_enum!(TopicAssignmentStatus, "lowercase", {
    Assigned,
    Outlier,
});

wire_enum!(
    /// How a facet clusters its summaries: across every trace (`global`, the
    /// default) or separately within each label (`per_label`).
    TopicFacetClusteringMode, "snake_case", {
    Global,
    PerLabel,
});

wire_enum!(
    /// Display color of a facet label.
    TopicFacetLabelColor, "lowercase", {
    Violet,
    Blue,
    Amber,
    Pink,
    Green,
    Teal,
});

/// Which traces a snapshot summarizes when it may create new summaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TopicSnapshotSelection {
    Random,
    Latest,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicFacet {
    pub id: String,
    pub name: String,
    pub description: String,
    pub is_built_in: bool,
    /// Whether a live map runs the facet.
    pub active: bool,
    /// Prefixed IDs (`live_<id>`) of the live maps that include the facet.
    #[serde(default)]
    pub live_map_ids: Vec<String>,
    /// Latest facet version.
    pub version: i64,
    /// Prompt of the latest version.
    pub prompt: String,
}

/// A facet with its edit token and output settings (spec
/// `unstableTopicFacetDetail`), returned by `get_facet`, `create_facet` and
/// `update_facet`.
///
/// The added fields are `None` from servers older than the 2026-12-18 spec.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicFacetDetail {
    #[serde(flatten)]
    pub facet: TopicFacet,
    /// Link to the facet in the Langfuse UI.
    pub url: Option<String>,
    /// Opaque token to pass as `if_revision` to `update_facet`. It can change
    /// without a new facet version.
    pub revision: Option<String>,
    /// Label definition; `labels` is `None` for a facet without labels.
    pub output_definition: Option<TopicFacetOutputDefinition>,
    pub output_config: Option<TopicFacetOutputConfig>,
    /// Whether automatic processing is on for the project; `false` while the
    /// Topics model setup is incomplete.
    pub automatic_processing: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicFacetOutputDefinition {
    pub labels: Option<TopicFacetLabels>,
}

/// Labels a facet assigns to each trace (one label per trace).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicFacetLabels {
    pub description: Option<String>,
    pub options: Vec<TopicFacetLabelOption>,
    /// Always `false`: only single-label selection is supported.
    pub should_allow_multiple_matches: bool,
}

/// One label of a facet, read and sent in the same shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicFacetLabelOption {
    /// 1–64 characters, unique within the facet (case-insensitive).
    pub value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl TopicFacetLabelOption {
    /// A label without description.
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            description: None,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicFacetOutputConfig {
    pub clustering: TopicFacetClustering,
    pub display: TopicFacetDisplay,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicFacetClustering {
    pub mode: TopicFacetClusteringMode,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicFacetDisplay {
    #[serde(default)]
    pub hidden_labels: Vec<String>,
    /// Colors keyed by label value; `None` for automatic colors.
    pub label_colors: Option<HashMap<String, TopicFacetLabelColor>>,
}

/// Label definition sent by `create_facet` and `update_facet`.
///
/// On update, `labels: None` (sent as `{}`) removes the facet's labels.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicFacetOutputDefinitionInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<TopicFacetLabelsInput>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicFacetLabelsInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// 2–20 options with case-insensitively unique values.
    pub options: Vec<TopicFacetLabelOption>,
    /// Only `false` is supported, which is also the server default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub should_allow_multiple_matches: Option<bool>,
}

impl TopicFacetLabelsInput {
    /// Labels with these options and no description.
    pub fn new(options: Vec<TopicFacetLabelOption>) -> Self {
        Self {
            description: None,
            options,
            should_allow_multiple_matches: None,
        }
    }
}

/// Output settings sent by `create_facet` and `update_facet`. On update, an
/// unset field keeps the current setting. Changing them creates no new facet
/// version.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicFacetOutputConfigInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clustering: Option<TopicFacetClusteringInput>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<TopicFacetDisplayInput>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicFacetClusteringInput {
    /// `Global` when `None` on creation; on update, `None` keeps the current mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<TopicFacetClusteringMode>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicFacetDisplayInput {
    /// Empty when `None` on creation; on update, `None` keeps the current list
    /// and an empty list shows every label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hidden_labels: Option<Vec<String>>,
    /// Colors keyed by label value. On update, `None` keeps the current colors,
    /// a map replaces them and an empty map restores automatic colors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label_colors: Option<HashMap<String, TopicFacetLabelColor>>,
}

/// Body of `POST /api/public/unstable/topic-facets`: a custom facet, not yet
/// attached to any live map.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTopicFacetRequest {
    /// Idempotency key: 1–128 letters, digits, `_` or `-`. The same id with the
    /// same body, project and API key within 24 hours replays the request; a
    /// different body returns 409.
    pub request_id: String,
    pub name: String,
    /// Up to 500 characters; empty when `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Instructions for summarizing a trace, 10–10,000 characters.
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_definition: Option<TopicFacetOutputDefinitionInput>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_config: Option<TopicFacetOutputConfigInput>,
}

impl CreateTopicFacetRequest {
    /// A facet without description, labels or output settings.
    pub fn new(
        request_id: impl Into<String>,
        name: impl Into<String>,
        prompt: impl Into<String>,
    ) -> Self {
        Self {
            request_id: request_id.into(),
            name: name.into(),
            description: None,
            prompt: prompt.into(),
            output_definition: None,
            output_config: None,
        }
    }
}

/// Body of `PATCH /api/public/unstable/topic-facets/{facetId}`. Set at least
/// one field besides `if_revision`; unset fields are left unchanged.
///
/// Prompt and label changes create a new facet version, used for future
/// traces of every connected live map (no backfill; snapshots keep their
/// pinned versions). Built-in facets cannot be edited.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTopicFacetRequest {
    /// `revision` of the facet as last read; a stale one returns 409.
    pub if_revision: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// `Some` with `labels: None` removes the labels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_definition: Option<TopicFacetOutputDefinitionInput>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_config: Option<TopicFacetOutputConfigInput>,
}

impl UpdateTopicFacetRequest {
    /// An update of the facet at `if_revision` that changes nothing yet.
    pub fn new(if_revision: impl Into<String>) -> Self {
        Self {
            if_revision: if_revision.into(),
            prompt: None,
            output_definition: None,
            output_config: None,
        }
    }
}

/// A topic map: traces selected by a filter, clustered across its facets
/// (spec `unstableTopicMap`).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicMap {
    /// `live_<id>` or `snapshot_<id>`.
    pub id: String,
    pub kind: TopicMapKind,
    pub name: String,
    /// Whether automatic processing is enabled (live maps only).
    pub enabled: Option<bool>,
    /// Execution status (snapshots only): `queued`, `running`, `completed`,
    /// `completed_with_errors` or `failed`.
    pub status: Option<String>,
    /// Observation or trace filter selecting the map's traces, returned verbatim.
    pub filter: Vec<EvaluationRuleReadFilter>,
    /// Fraction of matching traces processed, between 0 and 1 (live maps only).
    pub sampling: Option<f64>,
    /// Fixed trace time window (snapshots only).
    pub window: Option<TopicWindow>,
    pub facet_ids: Vec<String>,
    /// Most recent completed refit across the map's facets (live maps only).
    pub last_refit_at: Option<DateTime<Utc>>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
    /// Serving clustering run and topic count of each facet.
    pub facets: Vec<TopicMapFacet>,
}

/// A topic map with its edit token and refresh state (spec
/// `unstableTopicMapDetail`), returned by `get_map`, `create_map` and
/// `update_map`.
///
/// The added fields are `None` from servers older than the 2026-12-18 spec.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicMapDetail {
    #[serde(flatten)]
    pub map: TopicMap,
    /// Link to the map in the Langfuse UI.
    pub url: Option<String>,
    /// Opaque token to pass as `if_revision` to `update_map` or `delete_map`.
    pub revision: Option<String>,
    /// Project-wide automatic processing, independent of the map's `enabled`;
    /// `false` while the Topics model setup is incomplete.
    pub automatic_processing: Option<bool>,
    /// Manual refresh state (live maps only; `None` for snapshots).
    pub refresh: Option<TopicMapRefresh>,
}

/// Manual refresh state of a live map.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicMapRefresh {
    pub running: bool,
    /// Attempts of the refresh named by `GetTopicMapParams::refresh_request_id`;
    /// `None` without it. They are independent of the run serving each facet.
    pub runs: Option<Vec<TopicMapRefreshAttempt>>,
    /// When the refresh cooldown ends; `None` when there is no cooldown.
    pub available_at: Option<DateTime<Utc>>,
}

/// Clustering run started for one facet by `refresh_map`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicMapRefreshRun {
    pub facet_id: String,
    pub run_id: String,
}

/// One facet's attempt of a manual refresh.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicMapRefreshAttempt {
    pub facet_id: String,
    pub run_id: String,
    pub facet_version: i64,
    /// `pending`, `running`, `completed`, `failed` or `skipped`.
    pub status: String,
    pub reason: Option<String>,
}

/// A saved version of a facet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicFacetVersion {
    pub facet_id: String,
    /// Positive version number.
    pub version: i64,
}

impl TopicFacetVersion {
    pub fn new(facet_id: impl Into<String>, version: i64) -> Self {
        Self {
            facet_id: facet_id.into(),
            version,
        }
    }
}

/// Body of `POST /api/public/unstable/topic-map-previews`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewTopicMapRequest {
    /// Trace time range of at most 7 days.
    pub window: TopicWindow,
    /// Up to 100 trace-compatible conditions that one observation must all
    /// match; empty matches every trace.
    pub filter: Vec<EvaluationRuleFilter>,
    /// Fraction of matching traces sampled deterministically, in (0, 1];
    /// 1 when `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampling: Option<f64>,
    /// Number of sampled trace references to return (1–10; needs trace read
    /// access). `None` returns counts only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample_limit: Option<i64>,
    /// Saved versions of 1–50 distinct facets whose reusable summaries to count.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facets: Option<Vec<TopicFacetVersion>>,
}

impl PreviewTopicMapRequest {
    /// A preview of `filter` over `window`, without sampling, examples or coverage.
    pub fn new(window: TopicWindow, filter: Vec<EvaluationRuleFilter>) -> Self {
        Self {
            window,
            filter,
            sampling: None,
            sample_limit: None,
            facets: None,
        }
    }
}

/// Response of `POST /api/public/unstable/topic-map-previews`. Every count is
/// an estimate.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewTopicMapResponse {
    /// Distinct matching traces before sampling.
    pub matched_trace_count: i64,
    /// Distinct sampled traces, before `sample_limit`.
    pub sampled_trace_count: i64,
    pub traces: Vec<TopicMapPreviewTrace>,
    /// One entry per requested facet version.
    pub coverage: Vec<TopicMapPreviewCoverage>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicMapPreviewTrace {
    pub trace_id: String,
    pub start_time: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicMapPreviewCoverage {
    pub facet_id: String,
    pub version: i64,
    /// Sampled traces with a reusable summary for this facet version.
    pub summarized_count: i64,
}

/// Body of `POST /api/public/unstable/topic-maps`, sent with its `kind`.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum CreateTopicMapRequest {
    /// A map of future traces (no backfill) that follows the latest facet versions.
    Live(CreateLiveTopicMapRequest),
    /// A one-off analysis of a fixed window with pinned facet versions.
    Snapshot(CreateSnapshotTopicMapRequest),
}

/// A live map to create (`kind: "live"`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateLiveTopicMapRequest {
    /// Idempotency key: 1–128 letters, digits, `_` or `-`. The same id with the
    /// same body, project and API key within 24 hours replays the request; a
    /// different body returns 409.
    pub request_id: String,
    pub name: String,
    /// Up to 100 trace-compatible conditions that one observation must all
    /// match; empty matches every trace.
    pub filter: Vec<EvaluationRuleFilter>,
    /// Fraction of matching traces to process, in (0, 1].
    pub sampling: f64,
    /// Process new traces while automatic processing is on for the project.
    pub enabled: bool,
    /// 1–50 distinct saved facet ids.
    pub facet_ids: Vec<String>,
}

/// A snapshot to create (`kind: "snapshot"`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSnapshotTopicMapRequest {
    /// Idempotency key: 1–128 letters, digits, `_` or `-`. The same id with the
    /// same body, project and API key within 24 hours replays the request; a
    /// different body returns 409.
    pub request_id: String,
    pub name: String,
    /// Up to 100 trace-compatible conditions that one observation must all
    /// match; empty matches every trace.
    pub filter: Vec<EvaluationRuleFilter>,
    /// Fixed trace window of at most 14 days.
    pub window: TopicWindow,
    /// Saved versions of 1–50 distinct facets to pin.
    pub facets: Vec<TopicFacetVersion>,
    /// Allow new summaries for the current facet versions; `None` only reuses
    /// existing summaries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summarize: Option<TopicSnapshotSummarize>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicSnapshotSummarize {
    /// Maximum number of new traces to summarize (1–1000); reused summaries
    /// do not count.
    pub limit: i64,
    pub selection: TopicSnapshotSelection,
}

/// Body of `PATCH /api/public/unstable/topic-maps/{mapId}` (live maps only).
/// Set at least one field besides `if_revision`; unset fields are left
/// unchanged and a list replaces the whole list. Disabling a map keeps its
/// results.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTopicMapRequest {
    /// `revision` of the map as last read; a stale one returns 409.
    pub if_revision: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<Vec<EvaluationRuleFilter>>,
    /// Fraction of matching traces to process, in (0, 1].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampling: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Complete replacement list of 1–50 distinct saved facet ids.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facet_ids: Option<Vec<String>>,
}

impl UpdateTopicMapRequest {
    /// An update of the map at `if_revision` that changes nothing yet.
    pub fn new(if_revision: impl Into<String>) -> Self {
        Self {
            if_revision: if_revision.into(),
            name: None,
            filter: None,
            sampling: None,
            enabled: None,
            facet_ids: None,
        }
    }
}

/// Body of `POST /api/public/unstable/topic-maps/{mapId}/refresh`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefreshTopicMapRequest {
    /// Idempotency key: 1–128 letters, digits, `_` or `-`. Also the
    /// `refresh_request_id` that reports the attempts through `get_map`.
    pub request_id: String,
}

impl RefreshTopicMapRequest {
    pub fn new(request_id: impl Into<String>) -> Self {
        Self {
            request_id: request_id.into(),
        }
    }
}

/// Response of `POST /api/public/unstable/topic-maps/{mapId}/refresh` (202:
/// accepted, not yet published).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefreshTopicMapResponse {
    pub map_id: String,
    /// When the next refresh is allowed.
    pub available_at: Option<DateTime<Utc>>,
    /// The run started for each facet.
    pub runs: Vec<TopicMapRefreshRun>,
}

/// Body of `DELETE /api/public/unstable/topic-maps/{mapId}`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteTopicMapRequest {
    /// `revision` of the map as last read; a stale one returns 409.
    pub if_revision: String,
    /// Must be `true`: the server rejects `false`.
    pub confirm: bool,
}

impl DeleteTopicMapRequest {
    /// A confirmed deletion of the map at `if_revision`.
    pub fn new(if_revision: impl Into<String>) -> Self {
        Self {
            if_revision: if_revision.into(),
            confirm: true,
        }
    }
}

/// Response of `DELETE /api/public/unstable/topic-maps/{mapId}`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteTopicMapResponse {
    pub id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicMapFacet {
    pub facet_id: String,
    pub facet_name: String,
    pub facet_version: i64,
    /// Serving clustering run; `None` before the first completed run.
    pub clustering_run_id: Option<String>,
    /// Facet execution outcome (snapshots only).
    pub outcome: Option<String>,
    pub completed_at: Option<DateTime<Utc>>,
    pub topic_count: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicFacetRef {
    pub id: String,
    pub name: String,
    pub version: i64,
}

/// Time window (trace start time; `from` inclusive, `to` exclusive).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicWindow {
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Topic {
    /// Stable id, kept across map updates; the id `unstable_topics.get` takes.
    /// `None` from servers older than the 2026-12-04 spec.
    pub stable_id: Option<String>,
    /// Id of this topic version.
    pub version_id: String,
    pub name: String,
    pub description: String,
    pub facet: TopicFacetRef,
    /// `live_<id>` or `snapshot_<id>`.
    /// `None` from servers older than the 2026-12-04 spec.
    pub map_id: Option<String>,
    /// `None` from servers older than the 2026-12-04 spec.
    pub map_kind: Option<TopicMapKind>,
    /// `None` from servers older than the 2026-12-04 spec.
    pub map_name: Option<String>,
    /// Serving clustering run that contains the topic.
    /// `None` from servers older than the 2026-12-04 spec.
    pub clustering_run_id: Option<String>,
    /// Traces in the window whose current result for this map and facet is this topic.
    pub trace_count: i64,
}

/// Response of `GET /api/public/unstable/topics/{topicStableId}`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicWithStatus {
    #[serde(flatten)]
    pub topic: Topic,
    /// Always true; retired topics are not returned.
    pub in_current_map: bool,
    pub window: TopicWindow,
}

/// Traces in the window by their current result for one facet.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicStatusCounts {
    pub assigned: i64,
    pub outlier: i64,
    pub awaiting_map: i64,
    pub not_applicable: i64,
    pub insufficient_input: i64,
    #[serde(default)]
    pub empty_input: i64,
    #[serde(default)]
    pub input_too_large: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicFacetCounts {
    pub facet: TopicFacetRef,
    /// `None` from servers older than the 2026-12-04 spec.
    pub map_id: Option<String>,
    /// `None` from servers older than the 2026-12-04 spec.
    pub map_kind: Option<TopicMapKind>,
    /// `None` from servers older than the 2026-12-04 spec.
    pub map_name: Option<String>,
    pub clustering_run_id: Option<String>,
    /// `None` from servers older than the 2026-12-04 spec.
    pub window: Option<TopicWindow>,
    pub counts: TopicStatusCounts,
}

/// Response of `GET /api/public/unstable/topics`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicList {
    /// Shared window of the query; `None` when the matched maps have distinct windows.
    pub window: Option<TopicWindow>,
    pub data: Vec<Topic>,
    /// Per-(map, facet) trace counts by status.
    pub facets: Vec<TopicFacetCounts>,
    pub meta: PageMeta,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicSummary {
    pub trace_id: String,
    pub trace_name: String,
    pub environment: String,
    /// Trace start time.
    pub timestamp: DateTime<Utc>,
    pub facet_id: String,
    pub facet_name: String,
    pub facet_version: i64,
    pub state: TopicSummaryState,
    /// Set when `state` is `complete`.
    pub summary: Option<String>,
    pub summary_truncated: bool,
    /// `None` from servers older than the 2026-12-04 spec.
    pub created_at: Option<DateTime<Utc>>,
}

/// Cursor metadata of summaries and assignments. Keep fetching until `cursor` is
/// `None`: a short (even empty) page may still have a cursor.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicResultListMeta {
    pub cursor: Option<String>,
    /// Set when the page is shorter than `limit` but more rows may follow.
    pub comment: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicSummaryList {
    /// Window the query read.
    pub window: TopicWindow,
    pub data: Vec<TopicSummary>,
    pub meta: TopicResultListMeta,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicAssignmentTopic {
    /// `None` from servers older than the 2026-12-04 spec.
    pub stable_id: Option<String>,
    /// Id of this topic version.
    pub version_id: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicAssignment {
    pub trace_id: String,
    /// Trace start time.
    pub timestamp: DateTime<Utc>,
    pub facet_id: String,
    pub facet_name: String,
    pub facet_version: i64,
    /// Map that produced the assignment (`live_<id>` or `snapshot_<id>`).
    /// `None` from servers older than the 2026-12-04 spec.
    pub map_id: Option<String>,
    /// `None` from servers older than the 2026-12-04 spec.
    pub map_kind: Option<TopicMapKind>,
    /// `None` from servers older than the 2026-12-04 spec.
    pub map_name: Option<String>,
    /// Clustering run that assigned the trace.
    pub clustering_run_id: Option<String>,
    pub status: TopicAssignmentStatus,
    /// Set when `status` is `assigned`.
    pub topic: Option<TopicAssignmentTopic>,
    /// `None` from servers older than the 2026-12-04 spec.
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicAssignmentList {
    /// Window the query read.
    pub window: TopicWindow,
    pub data: Vec<TopicAssignment>,
    pub meta: TopicResultListMeta,
}
