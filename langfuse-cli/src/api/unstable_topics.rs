//! `langfuse api unstable-topic-*` and `unstable-topics` (feature `unstable`;
//! Topics is in public beta).

use clap::{Args, ValueEnum};
use langfuse_rust_sdk::api::unstable_topics::{
    GetTopicParams, ListTopicAssignmentsParams, ListTopicFacetsParams, ListTopicMapsParams,
    ListTopicSummariesParams, ListTopicsParams,
};
use langfuse_rust_sdk::models::unstable_topics::{
    TopicMapKind, TopicResultsOrderBy, TopicsOrderBy,
};

use crate::args::{
    AllPages, CursorArgs, PageArgs, bool_value, date_time, json_text, tri_state, wire,
};
use crate::error::Result;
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

path_op! {
    GetMap {
        /// The map ID: live_<id> or snapshot_<id>
        map_id => "mapId",
    }
    meta = OperationMeta::new(
        "unstable-topic-maps", "get", "unstable_topics_getMap",
        HttpMethod::Get, "/api/public/unstable/topic-maps/{mapId}",
    );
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

resource! {
    pub enum FacetsCommand {
        /// List the Topics facets (by default the active ones)
        List(ListFacets),
        /// Get a Topics facet, inactive ones included
        Get(GetFacet),
    }
}

resource! {
    pub enum MapsCommand {
        /// List the topic maps: live maps (live_<id>) and snapshots (snapshot_<id>)
        List(ListMaps),
        /// Get a topic map
        Get(GetMap),
    }
}

resource! {
    pub enum TopicsCommand {
        /// List the topics with trace counts (by default of every live map)
        List(List),
        /// Get one topic by stable ID (live maps are searched first, then snapshots)
        Get(Get),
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
