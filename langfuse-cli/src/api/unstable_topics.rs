//! `langfuse api unstable-topic-*` and `unstable-topics` (feature `unstable`;
//! Topics is in public beta).

use clap::{Args, ValueEnum};
use langfuse_rust_sdk::api::unstable_topics::{
    GetTopicMapParams, GetTopicParams, ListTopicAssignmentsParams, ListTopicFacetsParams,
    ListTopicMapsParams, ListTopicSummariesParams, ListTopicsParams,
};
use langfuse_rust_sdk::models::unstable_topics::{
    TopicMapKind, TopicResultsOrderBy, TopicsOrderBy,
};
use serde_json::{Value, json};

use crate::args::{
    AllPages, BodyChannel, CursorArgs, ObjectBody, PageArgs, bool_value, date_time, expand_objects,
    expand_strings, json_object, json_text, json_value, tri_state, wire,
};
use crate::error::{CliError, Result};
use crate::operation::{Context, HttpMethod, Operation, OperationMeta, PreparedRequest};

/// Wire values of [`TopicMapKind`].
const MAP_KINDS: &[&str] = &["live", "snapshot"];

/// `--filter` of every Topics list.
#[derive(Debug, Args)]
#[command(next_help_heading = "Query")]
struct FilterQuery {
    /// JSON array of filter conditions, combined with AND with the other query flags
    #[arg(long, value_parser = json_text, value_name = "JSON")]
    filter: Option<String>,
}

/// The trace time window.
#[derive(Debug, Args)]
#[command(next_help_heading = "Query")]
struct Window {
    /// Start of the window, trace start time inclusive (RFC 3339) [default: 7 days before
    /// --to-timestamp for live maps, the snapshot's window for snapshots]
    #[arg(long, value_parser = date_time)]
    from_timestamp: Option<String>,
    /// End of the window, trace start time exclusive (RFC 3339) [default: now for live maps,
    /// the snapshot's window for snapshots]
    #[arg(long, value_parser = date_time)]
    to_timestamp: Option<String>,
}

/// The topic map a query is scoped to [default: every live map].
#[derive(Debug, Args)]
#[command(next_help_heading = "Query")]
struct MapQuery {
    /// Only this topic map: live_<id> or snapshot_<id>
    #[arg(long)]
    map_id: Option<String>,
    /// Only the maps with this name (case-insensitive), live maps and snapshots
    #[arg(long)]
    map_name: Option<String>,
    /// Only the maps of this kind: live or snapshot
    #[arg(long, value_parser = wire::<TopicMapKind>(MAP_KINDS))]
    map_kind: Option<TopicMapKind>,
}

/// The facet of a topic, summary or assignment.
#[derive(Debug, Args)]
#[command(next_help_heading = "Query")]
struct FacetQuery {
    /// Only this facet ID
    #[arg(long)]
    facet_id: Option<String>,
    /// Only the facets with this name (case-insensitive)
    #[arg(long)]
    facet_name: Option<String>,
}

/// The topic and trace of a summary or assignment.
#[derive(Debug, Args)]
#[command(next_help_heading = "Query")]
struct TopicQuery {
    /// Only this topic, by stable ID
    #[arg(long)]
    topic_stable_id: Option<String>,
    /// Only the topics with this name (case-insensitive)
    #[arg(long)]
    topic_name: Option<String>,
    /// Only this trace ID
    #[arg(long)]
    trace_id: Option<String>,
}

#[derive(Debug, Args)]
pub struct ListFacets {
    /// Only the facets with this name (case-insensitive)
    #[arg(long, help_heading = "Query")]
    name: Option<String>,
    /// Only the facets that are (or, with --no-active, are not) active in at least one live
    /// map [default without it and without an `active` filter: active facets only]
    #[arg(
        long,
        value_name = "BOOL",
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "true",
        value_parser = bool_value,
        overrides_with = "no_active",
        help_heading = "Query"
    )]
    active: Option<bool>,
    #[arg(long, hide = true, overrides_with = "active")]
    no_active: bool,
    #[command(flatten)]
    query: FilterQuery,
    #[command(flatten)]
    page: PageArgs,
    #[command(flatten)]
    all: AllPages,
}

impl Operation for ListFacets {
    const META: OperationMeta = OperationMeta::new(
        "unstable-topic-facets",
        "list",
        "unstable_topics_listFacets",
        HttpMethod::Get,
        "/api/public/unstable/topic-facets",
    )
    .page()
    .columns(&["id", "name", "description", "active", "version"]);

    fn prepare(&self, _ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        PreparedRequest::new(&Self::META).query(&ListTopicFacetsParams {
            name: self.name.clone(),
            active: tri_state(self.active, self.no_active),
            filter: self.query.filter.clone(),
            page: self.page.page,
            limit: self.page.limit,
        })
    }

    fn all_pages(&self) -> Option<&AllPages> {
        Some(&self.all)
    }
}

path_op! {
    GetFacet {
        /// The facet ID
        facet_id => "facetId",
    }
    meta = OperationMeta::new(
        "unstable-topic-facets", "get", "unstable_topics_getFacet",
        HttpMethod::Get, "/api/public/unstable/topic-facets/{facetId}",
    );
}

#[derive(Debug, Args)]
pub struct ListMaps {
    /// Only the maps of this kind: live or snapshot
    #[arg(long, value_parser = wire::<TopicMapKind>(MAP_KINDS), help_heading = "Query")]
    kind: Option<TopicMapKind>,
    /// Only the maps with this name (case-insensitive)
    #[arg(long, help_heading = "Query")]
    name: Option<String>,
    /// Only the live maps whose automatic processing is (or, with --no-enabled, is not) enabled
    #[arg(
        long,
        value_name = "BOOL",
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "true",
        value_parser = bool_value,
        overrides_with = "no_enabled",
        help_heading = "Query"
    )]
    enabled: Option<bool>,
    #[arg(long, hide = true, overrides_with = "enabled")]
    no_enabled: bool,
    /// Only the snapshots with this execution status: queued, running, completed,
    /// completed_with_errors or failed
    #[arg(long, help_heading = "Query")]
    status: Option<String>,
    #[command(flatten)]
    query: FilterQuery,
    #[command(flatten)]
    page: PageArgs,
    #[command(flatten)]
    all: AllPages,
}

impl Operation for ListMaps {
    const META: OperationMeta = OperationMeta::new(
        "unstable-topic-maps",
        "list",
        "unstable_topics_listMaps",
        HttpMethod::Get,
        "/api/public/unstable/topic-maps",
    )
    .page()
    .columns(&["id", "kind", "name", "enabled", "status", "updatedAt"]);

    fn prepare(&self, _ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        PreparedRequest::new(&Self::META).query(&ListTopicMapsParams {
            kind: self.kind,
            name: self.name.clone(),
            enabled: tri_state(self.enabled, self.no_enabled),
            status: self.status.clone(),
            filter: self.query.filter.clone(),
            page: self.page.page,
            limit: self.page.limit,
        })
    }

    fn all_pages(&self) -> Option<&AllPages> {
        Some(&self.all)
    }
}

#[derive(Debug, Args)]
pub struct GetMap {
    /// The map ID: live_<id> or snapshot_<id>
    map_id: String,
    /// Report the attempts of this manual refresh (the --request-id of `create-refresh`, same
    /// API key, within 24 hours; an unknown ID is 404)
    #[arg(long, help_heading = "Query")]
    refresh_request_id: Option<String>,
}

impl Operation for GetMap {
    const META: OperationMeta = OperationMeta::new(
        "unstable-topic-maps",
        "get",
        "unstable_topics_getMap",
        HttpMethod::Get,
        "/api/public/unstable/topic-maps/{mapId}",
    );

    fn prepare(&self, _ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        PreparedRequest::new(&Self::META)
            .path_param("mapId", &self.map_id)
            .query(&GetTopicMapParams {
                refresh_request_id: self.refresh_request_id.clone(),
            })
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum TopicsOrder {
    #[value(name = "traceCount.desc")]
    TraceCountDesc,
    #[value(name = "traceCount.asc")]
    TraceCountAsc,
    #[value(name = "name.asc")]
    NameAsc,
    #[value(name = "name.desc")]
    NameDesc,
}

impl From<TopicsOrder> for TopicsOrderBy {
    fn from(order: TopicsOrder) -> Self {
        match order {
            TopicsOrder::TraceCountDesc => TopicsOrderBy::TraceCountDesc,
            TopicsOrder::TraceCountAsc => TopicsOrderBy::TraceCountAsc,
            TopicsOrder::NameAsc => TopicsOrderBy::NameAsc,
            TopicsOrder::NameDesc => TopicsOrderBy::NameDesc,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum ResultsOrder {
    #[value(name = "timestamp.desc")]
    TimestampDesc,
    #[value(name = "timestamp.asc")]
    TimestampAsc,
}

impl From<ResultsOrder> for TopicResultsOrderBy {
    fn from(order: ResultsOrder) -> Self {
        match order {
            ResultsOrder::TimestampDesc => TopicResultsOrderBy::TimestampDesc,
            ResultsOrder::TimestampAsc => TopicResultsOrderBy::TimestampAsc,
        }
    }
}

#[derive(Debug, Args)]
pub struct List {
    #[command(flatten)]
    window: Window,
    #[command(flatten)]
    map: MapQuery,
    #[command(flatten)]
    facet: FacetQuery,
    #[command(flatten)]
    query: FilterQuery,
    /// Sort order [server default: traceCount.desc]
    #[arg(long, value_enum, help_heading = "Query")]
    order_by: Option<TopicsOrder>,
    #[command(flatten)]
    page: PageArgs,
    #[command(flatten)]
    all: AllPages,
}

impl Operation for List {
    const META: OperationMeta = OperationMeta::new(
        "unstable-topics",
        "list",
        "unstable_topics_list",
        HttpMethod::Get,
        "/api/public/unstable/topics",
    )
    .page()
    .columns(&["stableId", "name", "facet.name", "mapName", "traceCount"]);

    fn prepare(&self, _ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        PreparedRequest::new(&Self::META).query(&ListTopicsParams {
            from_timestamp: self.window.from_timestamp.clone(),
            to_timestamp: self.window.to_timestamp.clone(),
            map_id: self.map.map_id.clone(),
            map_name: self.map.map_name.clone(),
            map_kind: self.map.map_kind,
            facet_id: self.facet.facet_id.clone(),
            facet_name: self.facet.facet_name.clone(),
            filter: self.query.filter.clone(),
            order_by: self.order_by.map(Into::into),
            page: self.page.page,
            limit: self.page.limit,
        })
    }

    fn all_pages(&self) -> Option<&AllPages> {
        Some(&self.all)
    }
}

#[derive(Debug, Args)]
pub struct Get {
    /// The topic's stable ID
    topic_stable_id: String,
    #[command(flatten)]
    window: Window,
    #[command(flatten)]
    map: MapQuery,
}

impl Operation for Get {
    const META: OperationMeta = OperationMeta::new(
        "unstable-topics",
        "get",
        "unstable_topics_get",
        HttpMethod::Get,
        "/api/public/unstable/topics/{topicStableId}",
    );

    fn prepare(&self, _ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        PreparedRequest::new(&Self::META)
            .path_param("topicStableId", &self.topic_stable_id)
            .query(&GetTopicParams {
                from_timestamp: self.window.from_timestamp.clone(),
                to_timestamp: self.window.to_timestamp.clone(),
                map_id: self.map.map_id.clone(),
                map_name: self.map.map_name.clone(),
                map_kind: self.map.map_kind,
            })
    }
}

const _: () = assert!(
    <Get as Operation>::META.has_path_parameter("topicStableId"),
    "the path of Get has no parameter topicStableId"
);

#[derive(Debug, Args)]
pub struct ListSummaries {
    #[command(flatten)]
    window: Window,
    #[command(flatten)]
    map: MapQuery,
    #[command(flatten)]
    facet: FacetQuery,
    #[command(flatten)]
    topic: TopicQuery,
    /// Only the summaries in this state: complete, not_applicable, insufficient_input,
    /// empty_input or input_too_large
    #[arg(long, help_heading = "Query")]
    state: Option<String>,
    /// Only the summaries with this assignment status: assigned, outlier or awaiting_map
    #[arg(long, help_heading = "Query")]
    assignment_status: Option<String>,
    #[command(flatten)]
    query: FilterQuery,
    /// Truncate summaries to 500 characters [server default: false]
    #[arg(
        long,
        value_name = "BOOL",
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "true",
        value_parser = bool_value,
        overrides_with = "no_truncate_summaries",
        help_heading = "Query"
    )]
    truncate_summaries: Option<bool>,
    #[arg(long, hide = true, overrides_with = "truncate_summaries")]
    no_truncate_summaries: bool,
    /// Sort order [server default: timestamp.desc]
    #[arg(long, value_enum, help_heading = "Query")]
    order_by: Option<ResultsOrder>,
    #[command(flatten)]
    cursor: CursorArgs,
    #[command(flatten)]
    all: AllPages,
}

impl Operation for ListSummaries {
    const META: OperationMeta = OperationMeta::new(
        "unstable-topic-summaries",
        "list",
        "unstable_topics_listSummaries",
        HttpMethod::Get,
        "/api/public/unstable/topic-summaries",
    )
    .cursor()
    .columns(&["traceId", "facetName", "state", "summary", "timestamp"]);

    fn prepare(&self, _ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        PreparedRequest::new(&Self::META).query(&ListTopicSummariesParams {
            from_timestamp: self.window.from_timestamp.clone(),
            to_timestamp: self.window.to_timestamp.clone(),
            map_id: self.map.map_id.clone(),
            map_name: self.map.map_name.clone(),
            map_kind: self.map.map_kind,
            facet_id: self.facet.facet_id.clone(),
            facet_name: self.facet.facet_name.clone(),
            topic_stable_id: self.topic.topic_stable_id.clone(),
            topic_name: self.topic.topic_name.clone(),
            trace_id: self.topic.trace_id.clone(),
            state: self.state.clone(),
            assignment_status: self.assignment_status.clone(),
            filter: self.query.filter.clone(),
            truncate_summaries: tri_state(self.truncate_summaries, self.no_truncate_summaries),
            order_by: self.order_by.map(Into::into),
            limit: self.cursor.limit,
            cursor: self.cursor.cursor.clone(),
        })
    }

    fn all_pages(&self) -> Option<&AllPages> {
        Some(&self.all)
    }
}

#[derive(Debug, Args)]
pub struct ListAssignments {
    #[command(flatten)]
    window: Window,
    #[command(flatten)]
    map: MapQuery,
    #[command(flatten)]
    facet: FacetQuery,
    #[command(flatten)]
    topic: TopicQuery,
    /// Only the assignments with this status: assigned or outlier
    #[arg(long, help_heading = "Query")]
    status: Option<String>,
    #[command(flatten)]
    query: FilterQuery,
    /// Sort order [server default: timestamp.desc]
    #[arg(long, value_enum, help_heading = "Query")]
    order_by: Option<ResultsOrder>,
    #[command(flatten)]
    cursor: CursorArgs,
    #[command(flatten)]
    all: AllPages,
}

impl Operation for ListAssignments {
    const META: OperationMeta = OperationMeta::new(
        "unstable-topic-assignments",
        "list",
        "unstable_topics_listAssignments",
        HttpMethod::Get,
        "/api/public/unstable/topic-assignments",
    )
    .cursor()
    .columns(&[
        "traceId",
        "facetName",
        "mapName",
        "status",
        "topic.name",
        "timestamp",
    ]);

    fn prepare(&self, _ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        PreparedRequest::new(&Self::META).query(&ListTopicAssignmentsParams {
            from_timestamp: self.window.from_timestamp.clone(),
            to_timestamp: self.window.to_timestamp.clone(),
            map_id: self.map.map_id.clone(),
            map_name: self.map.map_name.clone(),
            map_kind: self.map.map_kind,
            facet_id: self.facet.facet_id.clone(),
            facet_name: self.facet.facet_name.clone(),
            topic_stable_id: self.topic.topic_stable_id.clone(),
            topic_name: self.topic.topic_name.clone(),
            trace_id: self.topic.trace_id.clone(),
            status: self.status.clone(),
            filter: self.query.filter.clone(),
            order_by: self.order_by.map(Into::into),
            limit: self.cursor.limit,
            cursor: self.cursor.cursor.clone(),
        })
    }

    fn all_pages(&self) -> Option<&AllPages> {
        Some(&self.all)
    }
}

// ── Writes ──────────────────────────────────────────────────────────────

/// Help of every `--request-id`.
const REQUEST_ID_HELP: &str = "Idempotency key: 1-128 letters, digits, `_` or `-`; the same ID \
    with the same body within 24 hours replays the request, a different body is 409";

/// `--filter` of a write: trace conditions, sent even when empty (`[]` matches every trace).
fn filter_items(values: &[Value]) -> Result<Option<Value>> {
    if values.is_empty() {
        return Ok(None);
    }
    Ok(Some(Value::Array(expand_objects("filter", values)?)))
}

/// `--facet-ids` of a live map, sent when given.
fn facet_ids(values: &[String]) -> Result<Option<Value>> {
    if values.is_empty() {
        return Ok(None);
    }
    let ids = expand_strings("facet-ids", values)?;
    Ok(Some(Value::Array(
        ids.into_iter().map(Value::String).collect(),
    )))
}

/// `--window-from` / `--window-to` as the `window` object.
fn window(from: Option<&String>, to: Option<&String>) -> Option<Value> {
    match (from, to) {
        (None, None) => None,
        (from, to) => Some(
            ObjectBody::new()
                .opt("from", from.cloned())
                .opt("to", to.cloned())
                .build(),
        ),
    }
}

#[derive(Debug, Args)]
pub struct CreateFacet {
    #[command(flatten)]
    fields: CreateFacetFields,
    #[command(flatten)]
    body: BodyChannel,
}

#[derive(Debug, Args)]
#[group(id = "body-fields", multiple = true, conflicts_with_all = ["body_json", "body_file"])]
#[command(next_help_heading = "Request body")]
struct CreateFacetFields {
    #[arg(long, help = REQUEST_ID_HELP, required_unless_present_any = ["body_json", "body_file"])]
    request_id: Option<String>,
    /// Name of the facet
    #[arg(long, required_unless_present_any = ["body_json", "body_file"])]
    name: Option<String>,
    /// Description of the facet
    #[arg(long)]
    description: Option<String>,
    /// Instructions for summarizing a trace (10-10,000 characters)
    #[arg(long, required_unless_present_any = ["body_json", "body_file"])]
    prompt: Option<String>,
    /// Labels as a JSON object {"labels": {"mode": …, "options": […]}}
    #[arg(long, value_parser = json_object, value_name = "JSON")]
    output_definition: Option<Value>,
    /// Clustering and display settings as a JSON object {"clustering": …, "display": …}
    #[arg(long, value_parser = json_object, value_name = "JSON")]
    output_config: Option<Value>,
}

impl Operation for CreateFacet {
    const META: OperationMeta = OperationMeta::new(
        "unstable-topic-facets",
        "create",
        "unstable_topics_createFacet",
        HttpMethod::Post,
        "/api/public/unstable/topic-facets",
    )
    .fields();

    fn prepare(&self, ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        let request = PreparedRequest::new(&Self::META);
        if let Some(body) = self.body.read(ctx)? {
            return Ok(request.body(body));
        }
        let f = &self.fields;
        Ok(request.body(
            ObjectBody::new()
                .opt("requestId", f.request_id.clone())
                .opt("name", f.name.clone())
                .opt("description", f.description.clone())
                .opt("prompt", f.prompt.clone())
                .opt("outputDefinition", f.output_definition.clone())
                .opt("outputConfig", f.output_config.clone())
                .build(),
        ))
    }
}

#[derive(Debug, Args)]
pub struct UpdateFacet {
    /// The facet ID
    facet_id: String,
    #[command(flatten)]
    fields: UpdateFacetFields,
    #[command(flatten)]
    body: BodyChannel,
}

#[derive(Debug, Args)]
#[group(id = "body-fields", multiple = true, conflicts_with_all = ["body_json", "body_file"])]
#[command(next_help_heading = "Request body")]
struct UpdateFacetFields {
    /// The facet's current `revision` (from `get`); a stale one is 409
    #[arg(long, required_unless_present_any = ["body_json", "body_file"])]
    if_revision: Option<String>,
    /// New instructions for summarizing a trace (a new facet version)
    #[arg(long)]
    prompt: Option<String>,
    /// New labels as a JSON object {"labels": …}; {"labels": null} removes them
    #[arg(long, value_parser = json_object, value_name = "JSON")]
    output_definition: Option<Value>,
    /// New clustering and display settings as a JSON object
    #[arg(long, value_parser = json_object, value_name = "JSON")]
    output_config: Option<Value>,
}

impl Operation for UpdateFacet {
    const META: OperationMeta = OperationMeta::new(
        "unstable-topic-facets",
        "update",
        "unstable_topics_updateFacet",
        HttpMethod::Patch,
        "/api/public/unstable/topic-facets/{facetId}",
    )
    .fields();

    fn prepare(&self, ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        let request = PreparedRequest::new(&Self::META).path_param("facetId", &self.facet_id);
        if let Some(body) = self.body.read(ctx)? {
            return Ok(request.body(body));
        }
        let f = &self.fields;
        Ok(request.body(
            ObjectBody::new()
                .opt("ifRevision", f.if_revision.clone())
                .opt("prompt", f.prompt.clone())
                .opt("outputDefinition", f.output_definition.clone())
                .opt("outputConfig", f.output_config.clone())
                .build(),
        ))
    }
}

#[derive(Debug, Args)]
pub struct PreviewMap {
    #[command(flatten)]
    fields: PreviewFields,
    #[command(flatten)]
    body: BodyChannel,
}

#[derive(Debug, Args)]
#[group(id = "body-fields", multiple = true, conflicts_with_all = ["body_json", "body_file"])]
#[command(next_help_heading = "Request body")]
struct PreviewFields {
    /// Start of the trace window (RFC 3339; at most 7 days before --window-to)
    #[arg(long, value_parser = date_time, required_unless_present_any = ["body_json", "body_file"])]
    window_from: Option<String>,
    /// End of the trace window (RFC 3339)
    #[arg(long, value_parser = date_time, required_unless_present_any = ["body_json", "body_file"])]
    window_to: Option<String>,
    /// Trace condition as a JSON object (repeatable, or one JSON array; '[]' matches every
    /// trace)
    #[arg(
        long,
        value_parser = json_value,
        value_name = "JSON",
        required_unless_present_any = ["body_json", "body_file"]
    )]
    filter: Vec<Value>,
    /// Fraction of matching traces to sample, greater than 0 and at most 1 [server default: 1]
    #[arg(long, value_name = "FRACTION")]
    sampling: Option<f64>,
    /// Number of example trace references to return (1-10; needs trace read access)
    #[arg(long, value_name = "N")]
    sample_limit: Option<i64>,
    /// Saved facet version to check for reusable summaries, as a JSON object {"facetId": …,
    /// "version": …} (repeatable, or one JSON array)
    #[arg(long, value_parser = json_value, value_name = "JSON")]
    facets: Vec<Value>,
}

impl Operation for PreviewMap {
    const META: OperationMeta = OperationMeta::new(
        "unstable-topic-map-previews",
        "create",
        "unstable_topics_previewMap",
        HttpMethod::Post,
        "/api/public/unstable/topic-map-previews",
    )
    .fields();

    fn prepare(&self, ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        let request = PreparedRequest::new(&Self::META);
        if let Some(body) = self.body.read(ctx)? {
            return Ok(request.body(body));
        }
        let f = &self.fields;
        Ok(request.body(
            ObjectBody::new()
                .opt(
                    "window",
                    window(f.window_from.as_ref(), f.window_to.as_ref()),
                )
                .opt("filter", filter_items(&f.filter)?)
                .opt("sampling", f.sampling)
                .opt("sampleLimit", f.sample_limit)
                .items("facets", expand_objects("facets", &f.facets)?)
                .build(),
        ))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum MapKind {
    Live,
    Snapshot,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum SnapshotSelection {
    Random,
    Latest,
}

impl SnapshotSelection {
    fn wire(self) -> &'static str {
        match self {
            Self::Random => "random",
            Self::Latest => "latest",
        }
    }
}

#[derive(Debug, Args)]
pub struct CreateMap {
    #[command(flatten)]
    fields: CreateMapFields,
    #[command(flatten)]
    body: BodyChannel,
}

#[derive(Debug, Args)]
#[group(id = "body-fields", multiple = true, conflicts_with_all = ["body_json", "body_file"])]
#[command(next_help_heading = "Request body")]
struct CreateMapFields {
    /// Kind of map; selects the body variant (also sent as `kind`)
    #[arg(long, value_enum, required_unless_present_any = ["body_json", "body_file"])]
    kind: Option<MapKind>,
    #[arg(long, help = REQUEST_ID_HELP, required_unless_present_any = ["body_json", "body_file"])]
    request_id: Option<String>,
    /// Name of the map
    #[arg(long, required_unless_present_any = ["body_json", "body_file"])]
    name: Option<String>,
    /// Trace condition as a JSON object (repeatable, or one JSON array; '[]' matches every
    /// trace)
    #[arg(
        long,
        value_parser = json_value,
        value_name = "JSON",
        required_unless_present_any = ["body_json", "body_file"]
    )]
    filter: Vec<Value>,
    /// live: fraction of matching traces to process, greater than 0 and at most 1
    #[arg(long, value_name = "FRACTION", required_if_eq("kind", "live"))]
    sampling: Option<f64>,
    /// live: whether new traces are processed automatically
    #[arg(
        long,
        value_name = "BOOL",
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "true",
        value_parser = bool_value,
        overrides_with = "no_enabled"
    )]
    enabled: Option<bool>,
    #[arg(long, hide = true, overrides_with = "enabled")]
    no_enabled: bool,
    /// live: facet ID (repeatable, or one JSON array)
    #[arg(long, value_name = "ID", required_if_eq("kind", "live"))]
    facet_ids: Vec<String>,
    /// snapshot: start of the trace window (RFC 3339)
    #[arg(long, value_parser = date_time, required_if_eq("kind", "snapshot"))]
    window_from: Option<String>,
    /// snapshot: end of the trace window (RFC 3339)
    #[arg(long, value_parser = date_time, required_if_eq("kind", "snapshot"))]
    window_to: Option<String>,
    /// snapshot: pinned facet version as a JSON object {"facetId": …, "version": …}
    /// (repeatable, or one JSON array)
    #[arg(long, value_parser = json_value, value_name = "JSON", required_if_eq("kind", "snapshot"))]
    facets: Vec<Value>,
    /// snapshot: summarize at most this many new traces (1-1000; needs --summarize-selection)
    #[arg(long, value_name = "N", requires = "summarize_selection")]
    summarize_limit: Option<i64>,
    /// snapshot: which traces to summarize (needs --summarize-limit)
    #[arg(long, value_enum, requires = "summarize_limit")]
    summarize_selection: Option<SnapshotSelection>,
}

impl Operation for CreateMap {
    const META: OperationMeta = OperationMeta::new(
        "unstable-topic-maps",
        "create",
        "unstable_topics_createMap",
        HttpMethod::Post,
        "/api/public/unstable/topic-maps",
    )
    .union("kind");

    fn prepare(&self, ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        let request = PreparedRequest::new(&Self::META);
        if let Some(body) = self.body.read(ctx)? {
            return Ok(request.body(body));
        }
        let f = &self.fields;
        let live_only =
            f.sampling.is_some() || f.enabled.is_some() || f.no_enabled || !f.facet_ids.is_empty();
        let snapshot_only = f.window_from.is_some()
            || f.window_to.is_some()
            || !f.facets.is_empty()
            || f.summarize_limit.is_some();
        let filter = filter_items(&f.filter)?;
        let common = |kind: &str| {
            ObjectBody::new()
                .opt("kind", Some(kind))
                .opt("requestId", f.request_id.clone())
                .opt("name", f.name.clone())
                .opt("filter", filter.clone())
        };
        let body = match f.kind {
            Some(MapKind::Live) if !snapshot_only => common("live")
                .opt("sampling", f.sampling)
                .opt(
                    "enabled",
                    Some(tri_state(f.enabled, f.no_enabled).ok_or_else(|| {
                        CliError::usage("--enabled or --no-enabled is required with --kind live")
                    })?),
                )
                .opt("facetIds", facet_ids(&f.facet_ids)?),
            Some(MapKind::Snapshot) if !live_only => common("snapshot")
                .opt(
                    "window",
                    window(f.window_from.as_ref(), f.window_to.as_ref()),
                )
                .items("facets", expand_objects("facets", &f.facets)?)
                .opt(
                    "summarize",
                    f.summarize_limit.zip(f.summarize_selection).map(
                        |(limit, selection)| json!({"limit": limit, "selection": selection.wire()}),
                    ),
                ),
            Some(MapKind::Live) => {
                return Err(CliError::usage(
                    "--window-from, --window-to, --facets and --summarize-* need --kind snapshot",
                ));
            }
            Some(MapKind::Snapshot) => {
                return Err(CliError::usage(
                    "--sampling, --enabled and --facet-ids need --kind live",
                ));
            }
            None => {
                return Err(CliError::usage(
                    "--kind is required to build the body from field flags",
                ));
            }
        };
        Ok(request.body(body.build()))
    }
}

#[derive(Debug, Args)]
pub struct UpdateMap {
    /// The map ID: live_<id> or snapshot_<id>
    map_id: String,
    #[command(flatten)]
    fields: UpdateMapFields,
    #[command(flatten)]
    body: BodyChannel,
}

#[derive(Debug, Args)]
#[group(id = "body-fields", multiple = true, conflicts_with_all = ["body_json", "body_file"])]
#[command(next_help_heading = "Request body")]
struct UpdateMapFields {
    /// The map's current `revision` (from `get`); a stale one is 409
    #[arg(long, required_unless_present_any = ["body_json", "body_file"])]
    if_revision: Option<String>,
    /// New name
    #[arg(long)]
    name: Option<String>,
    /// live: new trace condition as a JSON object (repeatable, or one JSON array; '[]' matches
    /// every trace)
    #[arg(long, value_parser = json_value, value_name = "JSON")]
    filter: Vec<Value>,
    /// live: new fraction of matching traces to process
    #[arg(long, value_name = "FRACTION")]
    sampling: Option<f64>,
    /// live: turn automatic processing of new traces on (or, with --no-enabled, off)
    #[arg(
        long,
        value_name = "BOOL",
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "true",
        value_parser = bool_value,
        overrides_with = "no_enabled"
    )]
    enabled: Option<bool>,
    #[arg(long, hide = true, overrides_with = "enabled")]
    no_enabled: bool,
    /// live: the new facet IDs (repeatable, or one JSON array)
    #[arg(long, value_name = "ID")]
    facet_ids: Vec<String>,
}

impl Operation for UpdateMap {
    const META: OperationMeta = OperationMeta::new(
        "unstable-topic-maps",
        "update",
        "unstable_topics_updateMap",
        HttpMethod::Patch,
        "/api/public/unstable/topic-maps/{mapId}",
    )
    .fields();

    fn prepare(&self, ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        let request = PreparedRequest::new(&Self::META).path_param("mapId", &self.map_id);
        if let Some(body) = self.body.read(ctx)? {
            return Ok(request.body(body));
        }
        let f = &self.fields;
        Ok(request.body(
            ObjectBody::new()
                .opt("ifRevision", f.if_revision.clone())
                .opt("name", f.name.clone())
                .opt("filter", filter_items(&f.filter)?)
                .opt("sampling", f.sampling)
                .opt("enabled", tri_state(f.enabled, f.no_enabled))
                .opt("facetIds", facet_ids(&f.facet_ids)?)
                .build(),
        ))
    }
}

#[derive(Debug, Args)]
pub struct DeleteMap {
    /// The map ID: live_<id> or snapshot_<id>
    map_id: String,
    #[command(flatten)]
    fields: DeleteMapFields,
    #[command(flatten)]
    body: BodyChannel,
}

#[derive(Debug, Args)]
#[group(id = "body-fields", multiple = true, conflicts_with_all = ["body_json", "body_file"])]
#[command(next_help_heading = "Request body")]
struct DeleteMapFields {
    /// The map's current `revision` (from `get`); a stale one is 409
    #[arg(long, required_unless_present_any = ["body_json", "body_file"])]
    if_revision: Option<String>,
    /// Confirm the deletion (sent as `confirm: true`; the server rejects anything else)
    #[arg(long, required_unless_present_any = ["body_json", "body_file"])]
    confirm: bool,
}

impl Operation for DeleteMap {
    const META: OperationMeta = OperationMeta::new(
        "unstable-topic-maps",
        "delete",
        "unstable_topics_deleteMap",
        HttpMethod::Delete,
        "/api/public/unstable/topic-maps/{mapId}",
    )
    .fields();

    fn prepare(&self, ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        let request = PreparedRequest::new(&Self::META).path_param("mapId", &self.map_id);
        if let Some(body) = self.body.read(ctx)? {
            return Ok(request.body(body));
        }
        let f = &self.fields;
        Ok(request.body(
            ObjectBody::new()
                .opt("ifRevision", f.if_revision.clone())
                .opt("confirm", f.confirm.then_some(true))
                .build(),
        ))
    }
}

#[derive(Debug, Args)]
pub struct RefreshMap {
    /// The live map ID: live_<id>
    map_id: String,
    #[command(flatten)]
    fields: RefreshFields,
    #[command(flatten)]
    body: BodyChannel,
}

#[derive(Debug, Args)]
#[group(id = "body-fields", multiple = true, conflicts_with_all = ["body_json", "body_file"])]
#[command(next_help_heading = "Request body")]
struct RefreshFields {
    #[arg(long, help = REQUEST_ID_HELP, required_unless_present_any = ["body_json", "body_file"])]
    request_id: Option<String>,
}

impl Operation for RefreshMap {
    const META: OperationMeta = OperationMeta::new(
        "unstable-topic-maps",
        "create-refresh",
        "unstable_topics_refreshMap",
        HttpMethod::Post,
        "/api/public/unstable/topic-maps/{mapId}/refresh",
    )
    .fields();

    fn prepare(&self, ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        let request = PreparedRequest::new(&Self::META).path_param("mapId", &self.map_id);
        if let Some(body) = self.body.read(ctx)? {
            return Ok(request.body(body));
        }
        Ok(request.body(
            ObjectBody::new()
                .opt("requestId", self.fields.request_id.clone())
                .build(),
        ))
    }
}

resource! {
    pub enum FacetsCommand {
        /// List the Topics facets (by default the active ones)
        List(ListFacets),
        /// Get a Topics facet, inactive ones included
        Get(GetFacet),
        /// Create a Topics facet: what to summarize per trace, with optional labels
        Create(CreateFacet),
        /// Update a Topics facet (a new prompt or output definition makes a new version)
        Update(UpdateFacet),
    }
}

resource! {
    pub enum MapsCommand {
        /// List the topic maps: live maps (live_<id>) and snapshots (snapshot_<id>)
        List(ListMaps),
        /// Get a topic map, with its revision and, with --refresh-request-id, a refresh's attempts
        Get(GetMap),
        /// Create a live topic map or a snapshot (--kind live|snapshot)
        Create(CreateMap),
        /// Update a topic map (name of any map; filter, sampling, enabled and facets of live maps)
        Update(UpdateMap),
        /// Delete a topic map (needs --if-revision and --confirm)
        Delete(DeleteMap),
        /// Start a manual refresh of a live map (202; follow it with `get --refresh-request-id`)
        CreateRefresh(RefreshMap),
    }
}

resource! {
    pub enum PreviewsCommand {
        /// Estimate a topic map without saving it: matching and sampled trace counts, sample
        /// traces and reusable summaries
        Create(PreviewMap),
    }
}

resource! {
    pub enum TopicsCommand {
        /// List the topics with trace counts (by default of every live map)
        List(List),
        /// Get one topic by stable ID (live maps are searched first, then snapshots)
        Get(Get),
        /// Create a Topics facet (alias of `unstable-topic-facets create`)
        Create(CreateFacet),
        /// Update a Topics facet (alias of `unstable-topic-facets update`)
        Update(UpdateFacet),
        /// Delete a topic map (alias of `unstable-topic-maps delete`)
        Delete(DeleteMap),
        /// Start a manual refresh of a live map (alias of `unstable-topic-maps create-refresh`)
        CreateRefresh(RefreshMap),
    }
}

resource! {
    pub enum SummariesCommand {
        /// List the current Topics summary per trace and facet (cursor pagination)
        List(ListSummaries),
    }
}

resource! {
    pub enum AssignmentsCommand {
        /// List the current topic per trace, facet and map (cursor pagination)
        List(ListAssignments),
    }
}
