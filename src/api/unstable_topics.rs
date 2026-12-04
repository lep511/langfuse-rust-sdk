//! Topics (unstable API in closed beta, feature `unstable`).
//!
//! Every `filter` parameter is a JSON-encoded array of
//! [`DashboardWidgetFilter`](crate::models::unstable_common::DashboardWidgetFilter)
//! conditions, combined with AND with the top-level parameters. Windows apply to
//! the trace start time and default to the last 7 days for live maps, or to each
//! snapshot's fixed window.
//!
//! The map parameters (`map_id`, `map_name`, `map_kind`) scope a query to topic
//! maps; without them, topics and assignments come from every live map.

use std::sync::Arc;

use serde::Serialize;

use crate::error::LangfuseError;
use crate::http::{HttpClient, encode_path_segment};
use crate::models::unstable_topics::{
    TopicAssignmentList, TopicFacet, TopicList, TopicMap, TopicMapKind, TopicResultsOrderBy,
    TopicSummaryList, TopicWithStatus, TopicsOrderBy,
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
    pub async fn get_map(&self, map_id: &str) -> Result<TopicMap, LangfuseError> {
        self.http
            .get(&format!(
                "/api/public/unstable/topic-maps/{}",
                encode_path_segment(map_id)
            ))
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
    pub async fn get_facet(&self, facet_id: &str) -> Result<TopicFacet, LangfuseError> {
        self.http
            .get(&format!(
                "/api/public/unstable/topic-facets/{}",
                encode_path_segment(facet_id)
            ))
            .await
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
