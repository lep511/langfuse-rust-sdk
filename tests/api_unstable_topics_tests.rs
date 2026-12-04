#![cfg(feature = "unstable")]

mod common;

use common::*;
use langfuse_rust_sdk::api::unstable_topics::*;
use langfuse_rust_sdk::models::unstable_topics::*;
use serde_json::{Value, json};
use wiremock::Mock;
use wiremock::matchers::{method, path};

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

    let map = client
        .unstable_topics
        .get_map("snapshot_s-1")
        .await
        .unwrap();
    assert_eq!(map.facets[0].clustering_run_id.as_deref(), Some("run-1"));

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

    let facet = client.unstable_topics.get_facet("f-1").await.unwrap();
    assert!(!facet.active);
    assert!(facet.live_map_ids.is_empty());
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
