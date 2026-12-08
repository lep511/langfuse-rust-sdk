mod common;

use common::*;
use langfuse_rust_sdk::api::models::ListModelsParams;
use langfuse_rust_sdk::models::enums::ModelUsageUnit;
use langfuse_rust_sdk::models::models_api::{CreateModelRequest, ModelScope};
use serde_json::{Value, json};
use wiremock::matchers::{body_partial_json, method, path, query_param, query_param_is_missing};
use wiremock::{Mock, ResponseTemplate};

fn model_json() -> Value {
    json!({
        "id": "m-1",
        "modelName": "my-llm",
        "matchPattern": "(?i)^my-llm$",
        "startDate": "2025-01-01T00:00:00.000Z",
        "unit": "TOKENS",
        "inputPrice": 0.001,
        "outputPrice": 0.002,
        "totalPrice": null,
        "tokenizerId": null,
        "tokenizerConfig": null,
        "scope": "PROJECT",
        "isLangfuseManaged": false,
        "createdAt": TS,
        "prices": {"input": {"price": 0.001}},
        "pricingTiers": []
    })
}

#[tokio::test]
async fn list_models_parses_iso_start_date() {
    let (client, server) = test_client().await;
    Mock::given(method("GET"))
        .and(path("/api/public/models"))
        .and(query_param("limit", "20"))
        .and(query_param_is_missing("scope"))
        .respond_with(json(
            200,
            json!({"data": [model_json()], "meta": {"page": 1, "limit": 20, "totalItems": 1, "totalPages": 1}}),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let page = client
        .models
        .list(&ListModelsParams {
            limit: Some(20),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(page.data[0].scope, Some(ModelScope::Project));
    let start = page.data[0].start_date.unwrap();
    assert_eq!(start.to_rfc3339(), "2025-01-01T00:00:00+00:00");
}

#[tokio::test]
async fn list_models_filters_by_scope() {
    let (client, server) = test_client().await;
    let mut organization_model = model_json();
    organization_model["scope"] = json!("ORGANIZATION");
    Mock::given(method("GET"))
        .and(path("/api/public/models"))
        .respond_with(json(
            200,
            json!({"data": [organization_model], "meta": {"page": 2, "limit": 10, "totalItems": 11, "totalPages": 2}}),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let page = client
        .models
        .list(&ListModelsParams {
            page: Some(2),
            limit: Some(10),
            scope: Some(ModelScope::Organization),
        })
        .await
        .unwrap();
    assert_eq!(page.data[0].scope, Some(ModelScope::Organization));
    let request = single_request(&server).await;
    assert_eq!(request.url.path(), "/api/public/models");
    assert_eq!(
        query_pairs(&request),
        [("page", "2"), ("limit", "10"), ("scope", "ORGANIZATION")]
            .map(|(k, v)| (k.to_string(), v.to_string()))
    );
}

#[tokio::test]
async fn create_get_upsert_delete_model() {
    let (client, server) = test_client().await;
    Mock::given(method("POST"))
        .and(path("/api/public/models"))
        .and(body_partial_json(
            json!({"modelName": "my-llm", "unit": "TOKENS"}),
        ))
        .respond_with(json(200, model_json()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/public/models/m-1"))
        .respond_with(json(200, model_json()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api/public/models/m-1"))
        .and(body_partial_json(
            json!({"startDate": "2025-01-01T00:00:00Z"}),
        ))
        .respond_with(json(200, model_json()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api/public/models/m-1"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;

    let req = CreateModelRequest::new("my-llm", "(?i)^my-llm$", ModelUsageUnit::Tokens);
    client.models.create(&req).await.unwrap();
    client.models.get("m-1").await.unwrap();
    let upsert = CreateModelRequest {
        start_date: Some("2025-01-01T00:00:00Z".parse().unwrap()),
        ..req
    };
    client.models.update("m-1", &upsert).await.unwrap();
    client.models.delete("m-1").await.unwrap();
}
