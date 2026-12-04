mod common;

use std::collections::HashMap;

use common::*;
use langfuse_rust_sdk::api::organization_models::ListOrganizationModelsParams;
use langfuse_rust_sdk::models::models_api::{ModelScope, PricingTierInput};
use langfuse_rust_sdk::models::organization_models::{
    OrganizationModelScopeFilter, UpsertOrganizationModelRequest,
};
use serde_json::{Value, json};
use wiremock::Mock;
use wiremock::matchers::{body_json, method, path};

const BASE: &str = "/api/public/organizations/models";

fn model_json() -> Value {
    json!({
        "id": "om-1",
        "scope": "ORGANIZATION",
        "modelName": "my-llm",
        "matchPattern": "(?i)^my-llm$",
        "pricingTiers": [{
            "id": "t-1", "name": "Standard", "isDefault": true, "priority": 0,
            "conditions": [], "prices": {"input": 0.001}
        }],
        "createdAt": TS,
        "updatedAt": TS
    })
}

#[tokio::test]
async fn list_organization_models_with_scope_and_search() {
    let (client, server) = test_client().await;
    Mock::given(method("GET"))
        .and(path(BASE))
        .respond_with(json(
            200,
            json!({"data": [model_json()], "meta": {"page": 1, "limit": 50, "totalItems": 1, "totalPages": 1}}),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let page = client
        .organization_models
        .list(&ListOrganizationModelsParams {
            scope: Some(OrganizationModelScopeFilter::All),
            search: Some("llm".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(page.data[0].scope, ModelScope::Organization);
    assert_eq!(page.data[0].pricing_tiers[0].prices["input"], 0.001);
    let req = single_request(&server).await;
    assert_eq!(
        query_pairs(&req),
        vec![
            ("scope".to_string(), "ALL".to_string()),
            ("search".to_string(), "llm".to_string()),
        ]
    );
}

#[tokio::test]
async fn upsert_get_delete_organization_model() {
    let (client, server) = test_client().await;
    Mock::given(method("PUT"))
        .and(path(BASE))
        .and(body_json(json!({
            "modelName": "my-llm",
            "matchPattern": "(?i)^my-llm$",
            "pricingTiers": [{
                "name": "Standard", "isDefault": true, "priority": 0,
                "conditions": [], "prices": {"input": 0.001}
            }]
        })))
        .respond_with(json(200, model_json()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{BASE}/om%2F1")))
        .respond_with(json(200, model_json()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("{BASE}/om-1")))
        .respond_with(json(200, json!({"message": "Model deleted"})))
        .expect(1)
        .mount(&server)
        .await;

    let tier = PricingTierInput {
        name: "Standard".into(),
        is_default: Some(true),
        priority: 0,
        conditions: vec![],
        prices: HashMap::from([("input".to_string(), 0.001)]),
    };
    let model = client
        .organization_models
        .upsert(&UpsertOrganizationModelRequest::new(
            "my-llm",
            "(?i)^my-llm$",
            vec![tier],
        ))
        .await
        .unwrap();
    assert_eq!(model.id, "om-1");
    client.organization_models.get("om/1").await.unwrap();
    let deleted = client.organization_models.delete("om-1").await.unwrap();
    assert_eq!(deleted.message, "Model deleted");
}
