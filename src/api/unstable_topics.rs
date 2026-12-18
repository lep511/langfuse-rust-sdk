//! Topics (unstable API in public beta, feature `unstable`).
//!
//! Every `filter` query parameter is a JSON-encoded array of
//! [`DashboardWidgetFilter`](crate::models::unstable_common::DashboardWidgetFilter)
//! conditions, combined with AND with the top-level parameters. Windows apply to
//! the trace start time and default to the last 7 days for live maps, or to each
//! snapshot's fixed window. The `filter` of a map (in the bodies that preview,
//! create or update one) is a list of typed
//! [`EvaluationRuleFilter`](crate::models::evaluation_rules::EvaluationRuleFilter)
//! conditions.
//!
//! The map parameters (`map_id`, `map_name`, `map_kind`) scope a query to topic
//! maps; without them, topics and assignments come from every live map.
//!
//! Writes need the `topics:read` and `topics:CUD` permissions and a project
//! with Topics set up; processing traces and naming topics may incur model
//! charges. Error bodies follow
//! [`UnstablePublicApiError`](crate::models::unstable_common::UnstablePublicApiError).

use std::sync::Arc;

use serde::Serialize;

use crate::error::LangfuseError;
use crate::http::{CallOptions, HttpClient, encode_path_segment};
use crate::models::unstable_topics::{
    CreateTopicFacetRequest, CreateTopicMapRequest, DeleteTopicMapRequest, DeleteTopicMapResponse,
    PreviewTopicMapRequest, PreviewTopicMapResponse, RefreshTopicMapRequest,
    RefreshTopicMapResponse, TopicAssignmentList, TopicFacet, TopicFacetDetail, TopicList,
    TopicMap, TopicMapDetail, TopicMapKind, TopicResultsOrderBy, TopicSummaryList, TopicWithStatus,
    TopicsOrderBy, UpdateTopicFacetRequest, UpdateTopicMapRequest,
};
use crate::pagination::{Pages, Paginated, impl_page_query, paginate_pages};

#[derive(Clone)]
pub struct UnstableTopicsClient {
    pub(crate) http: Arc<HttpClient>,
}

/// Query of `GET /api/public/unstable/topic-facets`.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListTopicFacetsParams {
    /// Facet name (case-insensitive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Whether the facet is active in at least one live map. Without it (and
    /// without an `active` filter condition) only active facets are returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// Max 100, default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl_page_query!(ListTopicFacetsParams);

/// Query of `GET /api/public/unstable/topic-maps`.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListTopicMapsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<TopicMapKind>,
    /// Map name (case-insensitive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Live maps by whether automatic processing is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Snapshots by execution status (`queued`, `running`, `completed`,
    /// `completed_with_errors`, `failed`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// Max 100, default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl_page_query!(ListTopicMapsParams);

/// Query of `GET /api/public/unstable/topic-maps/{mapId}`.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GetTopicMapParams {
    /// `request_id` of a manual refresh of this map, accepted with the same API
    /// key within 24 hours: fills
    /// [`TopicMapRefresh::runs`](crate::models::unstable_topics::TopicMapRefresh::runs).
    /// An unknown id returns 404.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_request_id: Option<String>,
}

/// Query of `GET /api/public/unstable/topics`.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListTopicsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_timestamp: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_timestamp: Option<String>,
    /// `live_<id>` or `snapshot_<id>`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub map_id: Option<String>,
    /// Map name (case-insensitive), live maps and snapshots.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub map_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub map_kind: Option<TopicMapKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facet_id: Option<String>,
    /// Facet name (case-insensitive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facet_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<TopicsOrderBy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

/// Query of `GET /api/public/unstable/topics/{topicStableId}`. Without a map
/// parameter, live maps are searched first, then snapshots.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GetTopicParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_timestamp: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_timestamp: Option<String>,
    /// `live_<id>` or `snapshot_<id>`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub map_id: Option<String>,
    /// Map name (case-insensitive), live maps and snapshots.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub map_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub map_kind: Option<TopicMapKind>,
}

/// Query of `GET /api/public/unstable/topic-summaries` (cursor-paginated).
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListTopicSummariesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_timestamp: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_timestamp: Option<String>,
    /// `live_<id>` or `snapshot_<id>`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub map_id: Option<String>,
    /// Map name (case-insensitive), live maps and snapshots.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub map_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub map_kind: Option<TopicMapKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facet_id: Option<String>,
    /// Facet name (case-insensitive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facet_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic_stable_id: Option<String>,
    /// Topic name (case-insensitive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
    /// Summary state: `complete`, `not_applicable`, `insufficient_input`,
    /// `empty_input` or `input_too_large`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// `assigned`, `outlier` or `awaiting_map`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assignment_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncate_summaries: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<TopicResultsOrderBy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

/// Query of `GET /api/public/unstable/topic-assignments` (cursor-paginated).
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListTopicAssignmentsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_timestamp: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_timestamp: Option<String>,
    /// `live_<id>` or `snapshot_<id>`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub map_id: Option<String>,
    /// Map name (case-insensitive), live maps and snapshots.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub map_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub map_kind: Option<TopicMapKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facet_id: Option<String>,
    /// Facet name (case-insensitive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facet_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic_stable_id: Option<String>,
    /// Topic name (case-insensitive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
    /// `assigned` or `outlier`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<TopicResultsOrderBy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl UnstableTopicsClient {
    /// `GET /api/public/unstable/topic-maps`: live maps and snapshots.
    pub async fn list_maps(
        &self,
        params: &ListTopicMapsParams,
    ) -> Result<Paginated<TopicMap>, LangfuseError> {
        self.http
            .get_with_query("/api/public/unstable/topic-maps", params)
            .await
    }

    /// Lazily stream every page of [`list_maps`](Self::list_maps), following `meta.totalPages`;
    /// see [`pagination`](crate::pagination).
    pub fn list_maps_pages(&self, params: ListTopicMapsParams) -> Pages<'_, Paginated<TopicMap>> {
        paginate_pages(params, move |params| async move {
            self.list_maps(&params).await
        })
    }

    /// `GET /api/public/unstable/topic-maps/{mapId}` (`live_<id>` or `snapshot_<id>`).
    ///
    /// Its `revision` is the token for [`update_map`](Self::update_map) and
    /// [`delete_map`](Self::delete_map). Poll a snapshot here for its latest
    /// status (an interrupted job is reported as `failed`), and a refreshed live
    /// map for its serving runs.
    pub async fn get_map(
        &self,
        map_id: &str,
        params: &GetTopicMapParams,
    ) -> Result<TopicMapDetail, LangfuseError> {
        self.http.get_with_query(&map_path(map_id), params).await
    }

    /// `POST /api/public/unstable/topic-map-previews`: estimated matching and
    /// sampled trace counts for a map, without saving it or calling a model.
    ///
    /// A preview reserves no traces. When the query exceeds the resource limits,
    /// narrow the window or add filters. Needs `traces:read` too. It changes
    /// nothing, so it is retried like an idempotent request.
    pub async fn preview_map(
        &self,
        req: &PreviewTopicMapRequest,
    ) -> Result<PreviewTopicMapResponse, LangfuseError> {
        self.http
            .post_with_options("/api/public/unstable/topic-map-previews", req, idempotent())
            .await
    }

    /// `POST /api/public/unstable/topic-maps`: a live map (future traces only,
    /// no backfill) or a snapshot of a fixed window.
    ///
    /// Retried like an idempotent request: a retry sends the same `request_id`,
    /// which replays the first request instead of creating a second map. A
    /// project-wide pause still allows snapshots; a blocked provider rejects
    /// them with 409.
    pub async fn create_map(
        &self,
        req: &CreateTopicMapRequest,
    ) -> Result<TopicMapDetail, LangfuseError> {
        self.http
            .post_with_options("/api/public/unstable/topic-maps", req, idempotent())
            .await
    }

    /// `PATCH /api/public/unstable/topic-maps/{mapId}` (live maps only; a stale
    /// `if_revision` returns 409).
    pub async fn update_map(
        &self,
        map_id: &str,
        req: &UpdateTopicMapRequest,
    ) -> Result<TopicMapDetail, LangfuseError> {
        self.http.patch(&map_path(map_id), req).await
    }

    /// `DELETE /api/public/unstable/topic-maps/{mapId}`: a live map or snapshot
    /// and its runs. Shared summaries, source traces and past charges stay.
    ///
    /// Returns 409 if the map is busy, the snapshot queue state cannot be
    /// verified or `if_revision` is stale.
    pub async fn delete_map(
        &self,
        map_id: &str,
        req: &DeleteTopicMapRequest,
    ) -> Result<DeleteTopicMapResponse, LangfuseError> {
        self.http
            .delete_with_body_response(&map_path(map_id), req)
            .await
    }

    /// `POST /api/public/unstable/topic-maps/{mapId}/refresh`: a new clustering
    /// run for each facet of a live map, from the existing summaries and
    /// embeddings. Naming topics may incur model charges.
    ///
    /// The 202 response means accepted, not published: poll
    /// [`get_map`](Self::get_map), with the `request_id` as
    /// `refresh_request_id` to follow the attempts. Returns 409 while busy and
    /// 429 during the 15-minute cooldown. Retried like an idempotent request,
    /// with the same `request_id`.
    pub async fn refresh_map(
        &self,
        map_id: &str,
        req: &RefreshTopicMapRequest,
    ) -> Result<RefreshTopicMapResponse, LangfuseError> {
        self.http
            .post_with_options(&format!("{}/refresh", map_path(map_id)), req, idempotent())
            .await
    }

    /// `GET /api/public/unstable/topic-facets` (active facets unless `active` or
    /// `filter` says otherwise).
    pub async fn list_facets(
        &self,
        params: &ListTopicFacetsParams,
    ) -> Result<Paginated<TopicFacet>, LangfuseError> {
        self.http
            .get_with_query("/api/public/unstable/topic-facets", params)
            .await
    }

    /// Lazily stream every page of [`list_facets`](Self::list_facets), following `meta.totalPages`;
    /// see [`pagination`](crate::pagination).
    pub fn list_facets_pages(
        &self,
        params: ListTopicFacetsParams,
    ) -> Pages<'_, Paginated<TopicFacet>> {
        paginate_pages(params, move |params| async move {
            self.list_facets(&params).await
        })
    }

    /// `GET /api/public/unstable/topic-facets/{facetId}` (inactive facets included).
    ///
    /// Check `live_map_ids` before editing, and pass `revision` as
    /// `if_revision` to [`update_facet`](Self::update_facet).
    pub async fn get_facet(&self, facet_id: &str) -> Result<TopicFacetDetail, LangfuseError> {
        self.http.get(&facet_path(facet_id)).await
    }

    /// `POST /api/public/unstable/topic-facets`: a custom facet, attached to no
    /// live map and processing no trace (list it with `active: Some(false)`).
    ///
    /// Retried like an idempotent request, with the same `request_id`.
    pub async fn create_facet(
        &self,
        req: &CreateTopicFacetRequest,
    ) -> Result<TopicFacetDetail, LangfuseError> {
        self.http
            .post_with_options("/api/public/unstable/topic-facets", req, idempotent())
            .await
    }

    /// `PATCH /api/public/unstable/topic-facets/{facetId}`: prompt, labels or
    /// output settings (a stale `if_revision` returns 409).
    pub async fn update_facet(
        &self,
        facet_id: &str,
        req: &UpdateTopicFacetRequest,
    ) -> Result<TopicFacetDetail, LangfuseError> {
        self.http.patch(&facet_path(facet_id), req).await
    }

    /// `GET /api/public/unstable/topics`: topics of the current serving runs of
    /// the matched maps (every live map by default).
    pub async fn list(&self, params: &ListTopicsParams) -> Result<TopicList, LangfuseError> {
        self.http
            .get_with_query("/api/public/unstable/topics", params)
            .await
    }

    /// `GET /api/public/unstable/topics/{topicStableId}`
    pub async fn get(
        &self,
        topic_stable_id: &str,
        params: &GetTopicParams,
    ) -> Result<TopicWithStatus, LangfuseError> {
        self.http
            .get_with_query(
                &format!(
                    "/api/public/unstable/topics/{}",
                    encode_path_segment(topic_stable_id)
                ),
                params,
            )
            .await
    }

    /// `GET /api/public/unstable/topic-summaries`
    pub async fn list_summaries(
        &self,
        params: &ListTopicSummariesParams,
    ) -> Result<TopicSummaryList, LangfuseError> {
        self.http
            .get_with_query("/api/public/unstable/topic-summaries", params)
            .await
    }

    /// `GET /api/public/unstable/topic-assignments`
    pub async fn list_assignments(
        &self,
        params: &ListTopicAssignmentsParams,
    ) -> Result<TopicAssignmentList, LangfuseError> {
        self.http
            .get_with_query("/api/public/unstable/topic-assignments", params)
            .await
    }
}

/// Options of the POST requests that are safe to repeat: the preview changes
/// nothing, and the other bodies carry a `requestId` the server replays.
fn idempotent() -> CallOptions<'static> {
    CallOptions {
        idempotent: Some(true),
        ..CallOptions::default()
    }
}

fn map_path(map_id: &str) -> String {
    format!(
        "/api/public/unstable/topic-maps/{}",
        encode_path_segment(map_id)
    )
}

fn facet_path(facet_id: &str) -> String {
    format!(
        "/api/public/unstable/topic-facets/{}",
        encode_path_segment(facet_id)
    )
}
