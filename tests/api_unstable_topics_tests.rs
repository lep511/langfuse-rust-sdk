#![cfg(feature = "unstable")]

mod common;

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use common::*;
use langfuse_rust_sdk::LangfuseError;
use langfuse_rust_sdk::api::unstable_topics::*;
use langfuse_rust_sdk::models::evaluation_rules::{EvaluationRuleFilter, OptionsFilterOperator};
use langfuse_rust_sdk::models::unstable_common::UnstablePublicApiError;
use langfuse_rust_sdk::models::unstable_topics::*;
use serde_json::{Value, json};
use wiremock::Mock;
use wiremock::matchers::{body_json as body_matches, method, path, query_param};

const WINDOW: &str = "2024-06-08T10:30:00Z";

fn window() -> Value {
    json!({"from": WINDOW, "to": TS})
}

fn facet_ref() -> Value {
    json!({"id": "f-1", "name": "Issues", "version": 2})
}

fn topic_json() -> Value {
    json!({
        "stableId": "topic-1", "versionId": "tv-1", "name": "Login failures", "description": "Users cannot log in",
        "facet": facet_ref(), "mapId": "live_m-1", "mapKind": "live", "mapName": "Production",
        "clusteringRunId": "run-1", "traceCount": 12
    })
}

fn map_json() -> Value {
    json!({
        "id": "snapshot_s-1", "kind": "snapshot", "name": "June review",
        "enabled": null, "status": "completed",
        "filter": [{"type": "stringOptions", "column": "environment", "operator": "any of", "value": ["production"]}],
        "sampling": null, "window": window(), "facetIds": ["f-1"],
        "lastRefitAt": null, "createdAt": TS, "updatedAt": TS,
        "facets": [{
            "facetId": "f-1", "facetName": "Issues", "facetVersion": 2,
            "clusteringRunId": "run-1", "outcome": "completed", "completedAt": TS, "topicCount": 8
        }]
    })
}

#[tokio::test]
async fn list_maps_with_kind_and_get_map() {
    let (client, server) = test_client().await;
    Mock::given(method("GET"))
        .and(path("/api/public/unstable/topic-maps"))
        .respond_with(json(
            200,
            json!({"data": [map_json()], "meta": {"page": 1, "limit": 50, "totalItems": 1, "totalPages": 1}}),
        ))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/public/unstable/topic-maps/snapshot_s-1"))
        .respond_with(json(200, map_json()))
        .expect(1)
        .mount(&server)
        .await;

    let page = client
        .unstable_topics
        .list_maps(&ListTopicMapsParams {
            kind: Some(TopicMapKind::Snapshot),
            status: Some("completed".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    let map = &page.data[0];
    assert_eq!(map.kind, TopicMapKind::Snapshot);
    assert_eq!(map.filter[0].column, "environment");
    assert!(map.enabled.is_none());
    assert_eq!(map.facets[0].topic_count, 8);
    assert!(map.window.is_some());

    // A server older than the 2026-12-18 spec sends no detail fields.
    let detail = client
        .unstable_topics
        .get_map("snapshot_s-1", &Default::default())
        .await
        .unwrap();
    assert_eq!(
        detail.map.facets[0].clustering_run_id.as_deref(),
        Some("run-1")
    );
    assert!(detail.revision.is_none() && detail.url.is_none());
    assert!(detail.automatic_processing.is_none() && detail.refresh.is_none());

    let requests = server.received_requests().await.unwrap();
    assert_eq!(
        query_pairs(&requests[0]),
        vec![
            ("kind".to_string(), "snapshot".to_string()),
            ("status".to_string(), "completed".to_string())
        ]
    );
}

#[tokio::test]
async fn list_facets_with_filter() {
    let (client, server) = test_client().await;
    Mock::given(method("GET"))
        .and(path("/api/public/unstable/topic-facets"))
        .respond_with(json(
            200,
            json!({
                "data": [{
                    "id": "f-1", "name": "Issues", "description": "User issues", "isBuiltIn": true,
                    "active": true, "liveMapIds": ["live_m-1"], "version": 2, "prompt": "Classify..."
                }],
                "meta": {"page": 1, "limit": 50, "totalItems": 1, "totalPages": 1}
            }),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let filter = r#"[{"type":"boolean","column":"isBuiltIn","operator":"=","value":true}]"#;
    let page = client
        .unstable_topics
        .list_facets(&ListTopicFacetsParams {
            name: Some("issues".into()),
            active: Some(true),
            filter: Some(filter.into()),
            ..Default::default()
        })
        .await
        .unwrap();
    let facet = &page.data[0];
    assert!(facet.is_built_in);
    assert_eq!(facet.live_map_ids, vec!["live_m-1"]);
    let req = single_request(&server).await;
    assert_eq!(query_value(&req, "filter"), filter);
    assert_eq!(query_value(&req, "name"), "issues");
    assert_eq!(query_value(&req, "active"), "true");
}

#[tokio::test]
async fn get_facet() {
    let (client, server) = test_client().await;
    Mock::given(method("GET"))
        .and(path("/api/public/unstable/topic-facets/f-1"))
        .respond_with(json(
            200,
            json!({
                "id": "f-1", "name": "Issues", "description": "", "isBuiltIn": false,
                "active": false, "liveMapIds": [], "version": 1, "prompt": "p"
            }),
        ))
        .expect(1)
        .mount(&server)
        .await;

    // A server older than the 2026-12-18 spec sends no detail fields.
    let detail = client.unstable_topics.get_facet("f-1").await.unwrap();
    assert!(!detail.facet.active);
    assert!(detail.facet.live_map_ids.is_empty());
    assert!(detail.revision.is_none() && detail.output_config.is_none());
    assert!(detail.output_definition.is_none() && detail.automatic_processing.is_none());
}

#[tokio::test]
async fn list_topics_with_window_and_order() {
    let (client, server) = test_client().await;
    Mock::given(method("GET"))
        .and(path("/api/public/unstable/topics"))
        .respond_with(json(
            200,
            json!({
                "window": window(),
                "data": [topic_json()],
                "facets": [{
                    "facet": facet_ref(), "mapId": "live_m-1", "mapKind": "live", "mapName": "Production",
                    "clusteringRunId": "run-1", "window": window(),
                    "counts": {
                        "assigned": 12, "outlier": 1, "awaitingMap": 0, "notApplicable": 3,
                        "insufficientInput": 0, "emptyInput": 2, "inputTooLarge": 1
                    }
                }],
                "meta": {"page": 1, "limit": 50, "totalItems": 1, "totalPages": 1}
            }),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let list = client
        .unstable_topics
        .list(&ListTopicsParams {
            from_timestamp: Some(WINDOW.into()),
            to_timestamp: Some(TS.into()),
            map_kind: Some(TopicMapKind::Live),
            facet_name: Some("Issues".into()),
            order_by: Some(TopicsOrderBy::NameAsc),
            limit: Some(50),
            ..Default::default()
        })
        .await
        .unwrap();
    let topic = &list.data[0];
    assert_eq!(topic.trace_count, 12);
    assert_eq!(topic.stable_id.as_deref(), Some("topic-1"));
    assert_eq!(topic.map_kind, Some(TopicMapKind::Live));
    let counts = &list.facets[0].counts;
    assert_eq!(counts.not_applicable, 3);
    assert_eq!(counts.empty_input, 2);
    assert_eq!(counts.input_too_large, 1);
    assert_eq!(
        list.window.unwrap().to.to_rfc3339(),
        "2024-06-15T10:30:00+00:00"
    );

    let req = single_request(&server).await;
    assert_eq!(query_value(&req, "orderBy"), "name.asc");
    assert_eq!(query_value(&req, "fromTimestamp"), WINDOW);
    assert_eq!(query_value(&req, "mapKind"), "live");
    assert_eq!(query_value(&req, "facetName"), "Issues");
    assert_eq!(query_value(&req, "limit"), "50");
}

#[tokio::test]
async fn list_topics_without_shared_window() {
    let (client, server) = test_client().await;
    Mock::given(method("GET"))
        .and(path("/api/public/unstable/topics"))
        .respond_with(json(
            200,
            json!({
                "window": null, "data": [], "facets": [],
                "meta": {"page": 1, "limit": 50, "totalItems": 0, "totalPages": 0}
            }),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let list = client
        .unstable_topics
        .list(&ListTopicsParams::default())
        .await
        .unwrap();
    assert!(list.window.is_none());
}

#[tokio::test]
async fn get_topic_flattens_topic_fields() {
    let (client, server) = test_client().await;
    let mut body = topic_json();
    body["inCurrentMap"] = json!(true);
    body["window"] = window();
    Mock::given(method("GET"))
        .and(path("/api/public/unstable/topics/topic-1"))
        .respond_with(json(200, body))
        .expect(1)
        .mount(&server)
        .await;

    let topic = client
        .unstable_topics
        .get(
            "topic-1",
            &GetTopicParams {
                from_timestamp: Some(WINDOW.into()),
                map_id: Some("live_m-1".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(topic.in_current_map);
    assert_eq!(topic.topic.name, "Login failures");
    assert_eq!(topic.topic.facet.version, 2);
    assert_eq!(topic.topic.map_name.as_deref(), Some("Production"));
    let req = single_request(&server).await;
    assert_eq!(
        query_pairs(&req),
        vec![
            ("fromTimestamp".to_string(), WINDOW.to_string()),
            ("mapId".to_string(), "live_m-1".to_string())
        ]
    );
}

#[tokio::test]
async fn list_summaries_with_cursor() {
    let (client, server) = test_client().await;
    Mock::given(method("GET"))
        .and(path("/api/public/unstable/topic-summaries"))
        .respond_with(json(
            200,
            json!({
                "window": window(),
                "data": [{
                    "traceId": "t-1", "traceName": "chat", "environment": "production", "timestamp": TS,
                    "facetId": "f-1", "facetName": "Issues", "facetVersion": 2,
                    "state": "complete", "summary": "Login fails", "summaryTruncated": true, "createdAt": TS
                }, {
                    "traceId": "t-2", "traceName": "chat", "environment": "production", "timestamp": TS,
                    "facetId": "f-1", "facetName": "Issues", "facetVersion": 2,
                    "state": "input_too_large", "summary": null, "summaryTruncated": false, "createdAt": TS
                }],
                "meta": {"cursor": "next", "comment": "more rows may follow"}
            }),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let page = client
        .unstable_topics
        .list_summaries(&ListTopicSummariesParams {
            truncate_summaries: Some(true),
            order_by: Some(TopicResultsOrderBy::TimestampAsc),
            cursor: Some("c0".into()),
            topic_stable_id: Some("topic-1".into()),
            assignment_status: Some("awaiting_map".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(page.data[0].state, TopicSummaryState::Complete);
    assert_eq!(page.data[1].state, TopicSummaryState::InputTooLarge);
    assert_eq!(page.meta.cursor.as_deref(), Some("next"));
    assert_eq!(page.meta.comment.as_deref(), Some("more rows may follow"));

    let req = single_request(&server).await;
    assert_eq!(query_value(&req, "truncateSummaries"), "true");
    assert_eq!(query_value(&req, "orderBy"), "timestamp.asc");
    assert_eq!(query_value(&req, "cursor"), "c0");
    assert_eq!(query_value(&req, "topicStableId"), "topic-1");
    assert_eq!(query_value(&req, "assignmentStatus"), "awaiting_map");
}

#[tokio::test]
async fn list_assignments_last_page() {
    let (client, server) = test_client().await;
    Mock::given(method("GET"))
        .and(path("/api/public/unstable/topic-assignments"))
        .respond_with(json(
            200,
            json!({
                "window": window(),
                "data": [{
                    "traceId": "t-1", "timestamp": TS, "facetId": "f-1", "facetName": "Issues",
                    "facetVersion": 2, "mapId": "live_m-1", "mapKind": "live", "mapName": "Production",
                    "clusteringRunId": "run-1", "status": "assigned",
                    "topic": {"stableId": "topic-1", "versionId": "tv-1", "name": "Login failures"},
                    "createdAt": TS
                }, {
                    "traceId": "t-2", "timestamp": TS, "facetId": "f-1", "facetName": "Issues",
                    "facetVersion": 2, "mapId": "snapshot_s-1", "mapKind": "snapshot", "mapName": "June review",
                    "status": "outlier", "createdAt": TS
                }],
                "meta": {"cursor": null}
            }),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let page = client
        .unstable_topics
        .list_assignments(&ListTopicAssignmentsParams {
            limit: Some(2),
            status: Some("assigned".into()),
            trace_id: Some("t-1".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(page.data[0].status, TopicAssignmentStatus::Assigned);
    assert_eq!(
        page.data[0].topic.as_ref().unwrap().stable_id.as_deref(),
        Some("topic-1")
    );
    assert_eq!(page.data[1].status, TopicAssignmentStatus::Outlier);
    assert_eq!(page.data[1].map_kind, Some(TopicMapKind::Snapshot));
    assert!(page.data[1].topic.is_none());
    assert!(page.data[1].clustering_run_id.is_none());
    assert!(page.meta.cursor.is_none());

    let req = single_request(&server).await;
    assert_eq!(query_value(&req, "status"), "assigned");
    assert_eq!(query_value(&req, "traceId"), "t-1");
}

/// Servers older than the 2026-12-04 spec send the rule/run shape: no map
/// fields, no stable id and no `createdAt`. Reading them must not fail.
#[tokio::test]
async fn responses_of_older_servers_still_parse() {
    let (client, server) = test_client().await;
    Mock::given(method("GET"))
        .and(path("/api/public/unstable/topics"))
        .respond_with(json(
            200,
            json!({
                "window": window(),
                "data": [{
                    "id": "topic-1", "versionId": "tv-1", "name": "Login failures", "description": "",
                    "facet": facet_ref(), "ruleId": null, "runId": "run-1", "traceCount": 12
                }],
                "facets": [{
                    "facet": facet_ref(), "ruleId": null, "publishedRunId": "run-1",
                    "counts": {"assigned": 12, "outlier": 1, "awaitingMap": 0, "notApplicable": 3, "insufficientInput": 0}
                }],
                "meta": {"page": 1, "limit": 50, "totalItems": 1, "totalPages": 1}
            }),
        ))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/public/unstable/topic-summaries"))
        .respond_with(json(
            200,
            json!({
                "window": window(),
                "data": [{
                    "traceId": "t-1", "traceName": "chat", "environment": "production", "timestamp": TS,
                    "facetId": "f-1", "facetName": "Issues", "facetVersion": 2,
                    "state": "complete", "summary": "Login fails", "summaryTruncated": true, "processedAt": TS
                }],
                "meta": {"cursor": null}
            }),
        ))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/public/unstable/topic-assignments"))
        .respond_with(json(
            200,
            json!({
                "window": window(),
                "data": [{
                    "traceId": "t-1", "timestamp": TS, "facetId": "f-1", "facetName": "Issues",
                    "facetVersion": 2, "ruleId": null, "status": "assigned",
                    "topic": {"id": "topic-1", "versionId": "tv-1", "name": "Login failures"},
                    "runId": null, "assignedAt": TS
                }],
                "meta": {"cursor": null}
            }),
        ))
        .mount(&server)
        .await;

    let list = client
        .unstable_topics
        .list(&Default::default())
        .await
        .unwrap();
    let topic = &list.data[0];
    assert_eq!(topic.name, "Login failures");
    assert!(
        topic.stable_id.is_none() && topic.map_id.is_none() && topic.clustering_run_id.is_none()
    );
    let facet = &list.facets[0];
    assert!(facet.map_kind.is_none() && facet.window.is_none());
    assert_eq!(facet.counts.empty_input, 0);

    let summaries = client
        .unstable_topics
        .list_summaries(&Default::default())
        .await
        .unwrap();
    assert!(summaries.data[0].created_at.is_none());

    let assignments = client
        .unstable_topics
        .list_assignments(&Default::default())
        .await
        .unwrap();
    let assignment = &assignments.data[0];
    assert!(assignment.map_id.is_none() && assignment.created_at.is_none());
    assert!(assignment.topic.as_ref().unwrap().stable_id.is_none());
}

fn ts(value: &str) -> DateTime<Utc> {
    value.parse().unwrap()
}

fn request_window() -> TopicWindow {
    TopicWindow {
        from: ts(WINDOW),
        to: ts(TS),
    }
}

fn environment_filter() -> Vec<EvaluationRuleFilter> {
    vec![EvaluationRuleFilter::StringOptions {
        column: "environment".into(),
        operator: OptionsFilterOperator::AnyOf,
        value: vec!["production".into()],
    }]
}

fn environment_filter_json() -> Value {
    json!([{"type": "stringOptions", "column": "environment", "operator": "any of", "value": ["production"]}])
}

/// `map_json()` as a live map, with the fields of `unstableTopicMapDetail`.
fn live_map_detail_json(refresh: Value) -> Value {
    let mut map = map_json();
    let fields = map.as_object_mut().unwrap();
    fields.extend(
        json!({
            "id": "live_m-1", "kind": "live", "name": "Production", "enabled": true, "status": null,
            "sampling": 0.5, "window": null,
            "url": "https://cloud.langfuse.com/project/p-1/topics/maps/live_m-1",
            "revision": "rev-2", "automaticProcessing": true, "refresh": refresh
        })
        .as_object()
        .unwrap()
        .clone(),
    );
    map
}

fn facet_detail_json() -> Value {
    json!({
        "id": "f-9", "name": "Plan", "description": "Pricing plan asked about", "isBuiltIn": false,
        "active": false, "liveMapIds": [], "version": 1, "prompt": "Which plan does the user ask about?",
        "url": "https://cloud.langfuse.com/project/p-1/topics/facets/f-9", "revision": "frev-1",
        "outputDefinition": {"labels": {
            "description": "Plan", "shouldAllowMultipleMatches": false,
            "options": [{"value": "free", "description": null}, {"value": "pro", "description": "Paid plan"}]
        }},
        "outputConfig": {
            "clustering": {"mode": "per_label"},
            "display": {"hiddenLabels": ["free"], "labelColors": {"pro": "violet"}}
        },
        "automaticProcessing": true
    })
}

#[tokio::test]
async fn get_map_with_refresh_request_id_reports_attempts() {
    let (client, server) = test_client().await;
    Mock::given(method("GET"))
        .and(path("/api/public/unstable/topic-maps/live_m-1"))
        .and(query_param("refreshRequestId", "refresh-1"))
        .respond_with(json(
            200,
            live_map_detail_json(json!({
                "running": true,
                "availableAt": "2024-06-15T10:45:00Z",
                "runs": [{
                    "facetId": "f-1", "runId": "run-2", "facetVersion": 2,
                    "status": "skipped", "reason": "no new summaries"
                }]
            })),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let detail = client
        .unstable_topics
        .get_map(
            "live_m-1",
            &GetTopicMapParams {
                refresh_request_id: Some("refresh-1".into()),
            },
        )
        .await
        .unwrap();
    assert_eq!(detail.map.kind, TopicMapKind::Live);
    assert_eq!(detail.map.sampling, Some(0.5));
    assert_eq!(detail.revision.as_deref(), Some("rev-2"));
    assert_eq!(detail.automatic_processing, Some(true));
    assert!(detail.url.unwrap().ends_with("/live_m-1"));
    let refresh = detail.refresh.unwrap();
    assert!(refresh.running);
    assert_eq!(refresh.available_at, Some(ts("2024-06-15T10:45:00Z")));
    let attempt = &refresh.runs.unwrap()[0];
    assert_eq!(
        (attempt.facet_id.as_str(), attempt.run_id.as_str()),
        ("f-1", "run-2")
    );
    assert_eq!(attempt.facet_version, 2);
    assert_eq!(attempt.status, "skipped");
    assert_eq!(attempt.reason.as_deref(), Some("no new summaries"));
}

#[tokio::test]
async fn preview_map_sends_window_filter_and_facets() {
    let (client, server) = test_client().await;
    Mock::given(method("POST"))
        .and(path("/api/public/unstable/topic-map-previews"))
        .respond_with(json(
            200,
            json!({
                "matchedTraceCount": 1200, "sampledTraceCount": 600,
                "traces": [{"traceId": "t-1", "startTime": TS}],
                "coverage": [{"facetId": "f-1", "version": 2, "summarizedCount": 450}]
            }),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let preview = client
        .unstable_topics
        .preview_map(&PreviewTopicMapRequest {
            sampling: Some(0.5),
            sample_limit: Some(1),
            facets: Some(vec![TopicFacetVersion::new("f-1", 2)]),
            ..PreviewTopicMapRequest::new(request_window(), environment_filter())
        })
        .await
        .unwrap();
    assert_eq!(preview.matched_trace_count, 1200);
    assert_eq!(preview.sampled_trace_count, 600);
    assert_eq!(preview.traces[0].start_time, ts(TS));
    let coverage = &preview.coverage[0];
    assert_eq!((coverage.facet_id.as_str(), coverage.version), ("f-1", 2));
    assert_eq!(coverage.summarized_count, 450);

    let req = single_request(&server).await;
    assert_eq!(
        body_json(&req),
        json!({
            "window": {"from": WINDOW, "to": TS},
            "filter": environment_filter_json(),
            "sampling": 0.5, "sampleLimit": 1,
            "facets": [{"facetId": "f-1", "version": 2}]
        })
    );
}

#[tokio::test]
async fn preview_map_sends_only_window_and_filter_by_default() {
    let (client, server) = test_client().await;
    Mock::given(method("POST"))
        .and(path("/api/public/unstable/topic-map-previews"))
        .and(body_matches(
            json!({"window": {"from": WINDOW, "to": TS}, "filter": []}),
        ))
        .respond_with(json(
            200,
            json!({"matchedTraceCount": 0, "sampledTraceCount": 0, "traces": [], "coverage": []}),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let preview = client
        .unstable_topics
        .preview_map(&PreviewTopicMapRequest::new(request_window(), vec![]))
        .await
        .unwrap();
    assert!(preview.traces.is_empty() && preview.coverage.is_empty());
}

#[tokio::test]
async fn create_live_map_sends_kind_and_fields() {
    let (client, server) = test_client().await;
    Mock::given(method("POST"))
        .and(path("/api/public/unstable/topic-maps"))
        .respond_with(json(
            201,
            live_map_detail_json(json!({"running": false, "availableAt": null})),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let detail = client
        .unstable_topics
        .create_map(&CreateTopicMapRequest::Live(CreateLiveTopicMapRequest {
            request_id: "create-1".into(),
            name: "Production".into(),
            filter: environment_filter(),
            sampling: 0.5,
            enabled: true,
            facet_ids: vec!["f-1".into()],
        }))
        .await
        .unwrap();
    assert_eq!(detail.map.id, "live_m-1");
    let refresh = detail.refresh.unwrap();
    assert!(!refresh.running && refresh.available_at.is_none() && refresh.runs.is_none());

    let req = single_request(&server).await;
    assert_eq!(
        body_json(&req),
        json!({
            "kind": "live", "requestId": "create-1", "name": "Production",
            "filter": environment_filter_json(), "sampling": 0.5, "enabled": true,
            "facetIds": ["f-1"]
        })
    );
}

#[tokio::test]
async fn create_snapshot_map_sends_window_facets_and_summarize() {
    let (client, server) = test_client().await;
    let mut snapshot = map_json();
    snapshot.as_object_mut().unwrap().extend(
        json!({
            "status": "queued", "url": "https://cloud.langfuse.com/project/p-1/topics/maps/snapshot_s-1",
            "revision": "rev-1", "automaticProcessing": false, "refresh": null
        })
        .as_object()
        .unwrap()
        .clone(),
    );
    Mock::given(method("POST"))
        .and(path("/api/public/unstable/topic-maps"))
        .respond_with(json(201, snapshot))
        .expect(1)
        .mount(&server)
        .await;

    let detail = client
        .unstable_topics
        .create_map(&CreateTopicMapRequest::Snapshot(
            CreateSnapshotTopicMapRequest {
                request_id: "snap-1".into(),
                name: "June review".into(),
                filter: vec![],
                window: request_window(),
                facets: vec![TopicFacetVersion::new("f-1", 2)],
                summarize: Some(TopicSnapshotSummarize {
                    limit: 100,
                    selection: TopicSnapshotSelection::Latest,
                }),
            },
        ))
        .await
        .unwrap();
    assert_eq!(detail.map.kind, TopicMapKind::Snapshot);
    assert_eq!(detail.map.status.as_deref(), Some("queued"));
    assert_eq!(detail.automatic_processing, Some(false));
    assert!(detail.refresh.is_none());

    let req = single_request(&server).await;
    assert_eq!(
        body_json(&req),
        json!({
            "kind": "snapshot", "requestId": "snap-1", "name": "June review", "filter": [],
            "window": {"from": WINDOW, "to": TS},
            "facets": [{"facetId": "f-1", "version": 2}],
            "summarize": {"limit": 100, "selection": "latest"}
        })
    );
}

/// `requestId` makes a repeated create a replay, so the SDK retries it like an
/// idempotent request: a 500 is retried with the same body.
#[tokio::test]
async fn create_map_is_retried_with_the_same_request_id() {
    let (client, server) = test_client_with_retries(1).await;
    Mock::given(method("POST"))
        .and(path("/api/public/unstable/topic-maps"))
        .respond_with(json(
            500,
            json!({"message": "boom", "code": "internal_error"}),
        ))
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/public/unstable/topic-maps"))
        .respond_with(json(
            201,
            live_map_detail_json(json!({"running": false, "availableAt": null})),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let req = CreateTopicMapRequest::Live(CreateLiveTopicMapRequest {
        request_id: "create-1".into(),
        name: "Production".into(),
        filter: vec![],
        sampling: 1.0,
        enabled: false,
        facet_ids: vec!["f-1".into()],
    });
    let detail = client.unstable_topics.create_map(&req).await.unwrap();
    assert_eq!(detail.revision.as_deref(), Some("rev-2"));

    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);
    assert_eq!(body_json(&requests[0]), body_json(&requests[1]));
    assert_eq!(body_json(&requests[1])["requestId"], "create-1");
}

#[tokio::test]
async fn update_map_sends_only_the_changed_fields() {
    let (client, server) = test_client().await;
    Mock::given(method("PATCH"))
        .and(path("/api/public/unstable/topic-maps/live_m-1"))
        .and(body_matches(json!({
            "ifRevision": "rev-2", "enabled": false, "facetIds": ["f-1", "f-2"]
        })))
        .respond_with(json(
            200,
            live_map_detail_json(json!({"running": false, "availableAt": null})),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let detail = client
        .unstable_topics
        .update_map(
            "live_m-1",
            &UpdateTopicMapRequest {
                enabled: Some(false),
                facet_ids: Some(vec!["f-1".into(), "f-2".into()]),
                ..UpdateTopicMapRequest::new("rev-2")
            },
        )
        .await
        .unwrap();
    assert_eq!(detail.map.name, "Production");
}

#[tokio::test]
async fn update_map_with_a_stale_revision_is_a_conflict() {
    let (client, server) = test_client_with_retries(2).await;
    Mock::given(method("PATCH"))
        .and(path("/api/public/unstable/topic-maps/live_m-1"))
        .respond_with(json(
            409,
            json!({"message": "Revision is stale", "code": "conflict"}),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let err = client
        .unstable_topics
        .update_map(
            "live_m-1",
            &UpdateTopicMapRequest {
                name: Some("Renamed".into()),
                ..UpdateTopicMapRequest::new("rev-1")
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(err, LangfuseError::Conflict { .. }), "got {err:?}");
    let body = UnstablePublicApiError::from_error(&err).unwrap();
    assert_eq!(body.message, "Revision is stale");
}

#[tokio::test]
async fn delete_map_sends_revision_and_confirmation() {
    let (client, server) = test_client().await;
    Mock::given(method("DELETE"))
        .and(path("/api/public/unstable/topic-maps/snapshot_s%2F1"))
        .and(body_matches(
            json!({"ifRevision": "rev-1", "confirm": true}),
        ))
        .respond_with(json(200, json!({"id": "snapshot_s/1"})))
        .expect(1)
        .mount(&server)
        .await;

    let deleted = client
        .unstable_topics
        .delete_map("snapshot_s/1", &DeleteTopicMapRequest::new("rev-1"))
        .await
        .unwrap();
    assert_eq!(deleted.id, "snapshot_s/1");
}

#[tokio::test]
async fn refresh_map_returns_the_accepted_runs() {
    let (client, server) = test_client().await;
    Mock::given(method("POST"))
        .and(path("/api/public/unstable/topic-maps/live_m-1/refresh"))
        .and(body_matches(json!({"requestId": "refresh-1"})))
        .respond_with(json(
            202,
            json!({
                "mapId": "live_m-1", "availableAt": "2024-06-15T10:45:00Z",
                "runs": [{"facetId": "f-1", "runId": "run-2"}, {"facetId": "f-2", "runId": "run-3"}]
            }),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let accepted = client
        .unstable_topics
        .refresh_map("live_m-1", &RefreshTopicMapRequest::new("refresh-1"))
        .await
        .unwrap();
    assert_eq!(accepted.map_id, "live_m-1");
    assert_eq!(accepted.available_at, Some(ts("2024-06-15T10:45:00Z")));
    assert_eq!(accepted.runs.len(), 2);
    assert_eq!(accepted.runs[1].run_id, "run-3");
}

#[tokio::test]
async fn create_facet_with_labels_and_output_config() {
    let (client, server) = test_client().await;
    Mock::given(method("POST"))
        .and(path("/api/public/unstable/topic-facets"))
        .respond_with(json(201, facet_detail_json()))
        .expect(1)
        .mount(&server)
        .await;

    let detail = client
        .unstable_topics
        .create_facet(&CreateTopicFacetRequest {
            description: Some("Pricing plan asked about".into()),
            output_definition: Some(TopicFacetOutputDefinitionInput {
                labels: Some(TopicFacetLabelsInput {
                    description: Some("Plan".into()),
                    ..TopicFacetLabelsInput::new(vec![
                        TopicFacetLabelOption::new("free"),
                        TopicFacetLabelOption {
                            description: Some("Paid plan".into()),
                            ..TopicFacetLabelOption::new("pro")
                        },
                    ])
                }),
            }),
            output_config: Some(TopicFacetOutputConfigInput {
                clustering: Some(TopicFacetClusteringInput {
                    mode: Some(TopicFacetClusteringMode::PerLabel),
                }),
                display: Some(TopicFacetDisplayInput {
                    hidden_labels: Some(vec!["free".into()]),
                    label_colors: Some(HashMap::from([(
                        "pro".to_string(),
                        TopicFacetLabelColor::Violet,
                    )])),
                }),
            }),
            ..CreateTopicFacetRequest::new("facet-1", "Plan", "Which plan does the user ask about?")
        })
        .await
        .unwrap();

    assert_eq!(detail.facet.id, "f-9");
    assert_eq!(detail.revision.as_deref(), Some("frev-1"));
    let labels = detail.output_definition.unwrap().labels.unwrap();
    assert!(!labels.should_allow_multiple_matches);
    assert_eq!(labels.options[1].value, "pro");
    assert_eq!(labels.options[1].description.as_deref(), Some("Paid plan"));
    assert!(labels.options[0].description.is_none());
    let config = detail.output_config.unwrap();
    assert_eq!(config.clustering.mode, TopicFacetClusteringMode::PerLabel);
    assert_eq!(config.display.hidden_labels, vec!["free"]);
    assert_eq!(
        config.display.label_colors.unwrap()["pro"],
        TopicFacetLabelColor::Violet
    );

    let req = single_request(&server).await;
    assert_eq!(
        body_json(&req),
        json!({
            "requestId": "facet-1", "name": "Plan", "description": "Pricing plan asked about",
            "prompt": "Which plan does the user ask about?",
            "outputDefinition": {"labels": {
                "description": "Plan",
                "options": [{"value": "free"}, {"value": "pro", "description": "Paid plan"}]
            }},
            "outputConfig": {
                "clustering": {"mode": "per_label"},
                "display": {"hiddenLabels": ["free"], "labelColors": {"pro": "violet"}}
            }
        })
    );
}

#[tokio::test]
async fn create_facet_sends_only_the_required_fields_by_default() {
    let (client, server) = test_client().await;
    let mut facet = facet_detail_json();
    facet.as_object_mut().unwrap().extend(
        json!({
            "outputDefinition": null,
            "outputConfig": {"clustering": {"mode": "global"}, "display": {"hiddenLabels": [], "labelColors": null}}
        })
        .as_object()
        .unwrap()
        .clone(),
    );
    Mock::given(method("POST"))
        .and(path("/api/public/unstable/topic-facets"))
        .and(body_matches(json!({
            "requestId": "facet-2", "name": "Tone", "prompt": "Describe the user's tone."
        })))
        .respond_with(json(201, facet))
        .expect(1)
        .mount(&server)
        .await;

    let detail = client
        .unstable_topics
        .create_facet(&CreateTopicFacetRequest::new(
            "facet-2",
            "Tone",
            "Describe the user's tone.",
        ))
        .await
        .unwrap();
    assert!(detail.output_definition.is_none());
    let display = detail.output_config.unwrap().display;
    assert!(display.hidden_labels.is_empty() && display.label_colors.is_none());
}

#[tokio::test]
async fn update_facet_can_remove_labels_and_reset_colors() {
    let (client, server) = test_client().await;
    Mock::given(method("PATCH"))
        .and(path("/api/public/unstable/topic-facets/f-9"))
        .and(body_matches(json!({
            "ifRevision": "frev-1", "prompt": "Which plan, if any, does the user ask about?",
            "outputDefinition": {},
            "outputConfig": {"display": {"labelColors": {}}}
        })))
        .respond_with(json(200, facet_detail_json()))
        .expect(1)
        .mount(&server)
        .await;

    let detail = client
        .unstable_topics
        .update_facet(
            "f-9",
            &UpdateTopicFacetRequest {
                prompt: Some("Which plan, if any, does the user ask about?".into()),
                output_definition: Some(TopicFacetOutputDefinitionInput::default()),
                output_config: Some(TopicFacetOutputConfigInput {
                    display: Some(TopicFacetDisplayInput {
                        label_colors: Some(HashMap::new()),
                        ..Default::default()
                    }),
                    ..Default::default()
                }),
                ..UpdateTopicFacetRequest::new("frev-1")
            },
        )
        .await
        .unwrap();
    assert_eq!(detail.facet.name, "Plan");
}
