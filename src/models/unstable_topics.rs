//! Topics (unstable API in closed beta, feature `unstable`).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::evaluation_common::EvaluationRuleReadFilter;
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
#[derive(Debug, Clone, Deserialize)]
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
