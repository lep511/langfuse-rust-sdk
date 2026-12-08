mod common;

use common::*;
use langfuse_rust_sdk::api::scim::{ListScimGroupsParams, ListScimUsersParams, ScimGroupParams};
use langfuse_rust_sdk::models::scim::{
    CreateScimUserRequest, ReplaceScimUserRequest, ScimEmail, ScimGroupMemberReference,
    ScimGroupRequest, ScimName, ScimPatchOperation, ScimPatchRequest,
};
use serde_json::{Value, json};
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

const BASE: &str = "/api/public/scim";

fn user_json() -> Value {
    json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "id": "u-1",
        "userName": "ada@example.com",
        "displayName": "Ada Lovelace",
        "active": true,
        "name": {"formatted": "Ada Lovelace"},
        "emails": [{"primary": true, "value": "ada@example.com", "type": "work"}],
        "meta": {"resourceType": "User", "created": "2024-06-15T10:30:00Z", "lastModified": null}
    })
}

#[tokio::test]
async fn get_service_provider_config() {
    let (client, server) = test_client().await;
    Mock::given(method("GET"))
        .and(path(format!("{BASE}/ServiceProviderConfig")))
        .respond_with(json(
            200,
            json!({
                "schemas": ["urn:ietf:params:scim:schemas:core:2.0:ServiceProviderConfig"],
                "documentationUri": "https://langfuse.com/docs",
                "patch": {"supported": false},
                "bulk": {"supported": false, "maxOperations": 0, "maxPayloadSize": 0},
                "filter": {"supported": true, "maxResults": 100},
                "changePassword": {"supported": false},
                "sort": {"supported": false},
                "etag": {"supported": false},
                "authenticationSchemes": [{
                    "name": "HTTP Basic", "description": "Basic auth", "specUri": "https://tools.ietf.org/html/rfc7617",
                    "type": "httpbasic", "primary": true
                }],
                "meta": {"resourceType": "ServiceProviderConfig", "location": "/ServiceProviderConfig"}
            }),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let config = client.scim.get_service_provider_config().await.unwrap();
    assert!(config.filter.supported);
    assert_eq!(config.filter.max_results, 100);
    assert_eq!(config.authentication_schemes[0].r#type, "httpbasic");
}

#[tokio::test]
async fn get_resource_types_reads_capitalized_resources() {
    let (client, server) = test_client().await;
    Mock::given(method("GET"))
        .and(path(format!("{BASE}/ResourceTypes")))
        .respond_with(json(
            200,
            json!({
                "schemas": ["urn:ietf:params:scim:api:messages:2.0:ListResponse"],
                "totalResults": 1,
                "Resources": [{
                    "id": "User", "name": "User", "endpoint": "/Users", "description": "User Account",
                    "schema": "urn:ietf:params:scim:schemas:core:2.0:User",
                    "schemaExtensions": [{"schema": "urn:ext", "required": false}],
                    "meta": {"resourceType": "ResourceType", "location": "/ResourceTypes/User"}
                }]
            }),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let resp = client.scim.get_resource_types().await.unwrap();
    assert_eq!(resp.total_results, 1);
    assert_eq!(resp.resources[0].endpoint, "/Users");
    assert!(!resp.resources[0].schema_extensions[0].required);
}

#[tokio::test]
async fn get_schemas() {
    let (client, server) = test_client().await;
    Mock::given(method("GET"))
        .and(path(format!("{BASE}/Schemas")))
        .respond_with(json(
            200,
            json!({
                "schemas": ["urn:ietf:params:scim:api:messages:2.0:ListResponse"],
                "totalResults": 1,
                "Resources": [{
                    "id": "urn:ietf:params:scim:schemas:core:2.0:User", "name": "User",
                    "description": "User Account", "attributes": [{"name": "userName"}],
                    "meta": {"resourceType": "Schema", "location": "/Schemas/User"}
                }]
            }),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let resp = client.scim.get_schemas().await.unwrap();
    assert_eq!(resp.resources[0].attributes[0]["name"], "userName");
}

#[tokio::test]
async fn list_users_with_scim_pagination() {
    let (client, server) = test_client().await;
    Mock::given(method("GET"))
        .and(path(format!("{BASE}/Users")))
        .and(query_param("filter", r#"userName eq "ada@example.com""#))
        .and(query_param("startIndex", "1"))
        .and(query_param("count", "10"))
        .respond_with(json(
            200,
            json!({
                "schemas": ["urn:ietf:params:scim:api:messages:2.0:ListResponse"],
                "totalResults": 1, "startIndex": 1, "itemsPerPage": 10,
                "Resources": [user_json()]
            }),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let resp = client
        .scim
        .list_users(&ListScimUsersParams {
            filter: Some(r#"userName eq "ada@example.com""#.into()),
            start_index: Some(1),
            count: Some(10),
        })
        .await
        .unwrap();
    assert_eq!(resp.items_per_page, 10);
    assert_eq!(resp.resources[0].emails[0].r#type, "work");
}

#[tokio::test]
async fn create_user() {
    let (client, server) = test_client().await;
    Mock::given(method("POST"))
        .and(path(format!("{BASE}/Users")))
        .and(body_json(json!({
            "userName": "ada@example.com",
            "name": {"formatted": "Ada Lovelace"},
            "emails": [{"primary": true, "value": "ada@example.com", "type": "work"}],
            "active": true
        })))
        .respond_with(json(200, user_json()))
        .expect(1)
        .mount(&server)
        .await;

    let user = client
        .scim
        .create_user(&CreateScimUserRequest {
            user_name: "ada@example.com".into(),
            name: ScimName {
                formatted: Some("Ada Lovelace".into()),
            },
            emails: Some(vec![ScimEmail {
                primary: true,
                value: "ada@example.com".into(),
                r#type: "work".into(),
            }]),
            active: Some(true),
            password: None,
        })
        .await
        .unwrap();
    assert_eq!(user.meta.resource_type, "User");
    assert!(user.meta.last_modified.is_none());
}

#[tokio::test]
async fn get_user() {
    let (client, server) = test_client().await;
    Mock::given(method("GET"))
        .and(path(format!("{BASE}/Users/u-1")))
        .respond_with(json(200, user_json()))
        .expect(1)
        .mount(&server)
        .await;

    assert_eq!(
        client.scim.get_user("u-1").await.unwrap().user_name,
        "ada@example.com"
    );
}

#[tokio::test]
async fn delete_user_accepts_empty_object_and_204() {
    let (client, server) = test_client().await;
    Mock::given(method("DELETE"))
        .and(path(format!("{BASE}/Users/u-1")))
        .respond_with(json(200, json!({})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("{BASE}/Users/u-2")))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;

    client.scim.delete_user("u-1").await.unwrap();
    client.scim.delete_user("u-2").await.unwrap();
}

fn group_json() -> Value {
    json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:Group"],
        "id": "g-1",
        "displayName": "Engineering",
        "externalId": "okta-1",
        "members": [{
            "value": "u-1", "display": "ada@example.com",
            "$ref": "https://cloud.langfuse.com/api/public/scim/Users/u-1", "type": "User"
        }],
        "meta": {
            "resourceType": "Group", "created": "2024-06-15T10:30:00Z",
            "lastModified": "2024-06-15T10:30:00Z", "location": "/api/public/scim/Groups/g-1"
        }
    })
}

#[tokio::test]
async fn replace_user_returns_the_user() {
    let (client, server) = test_client().await;
    Mock::given(method("PUT"))
        .and(path(format!("{BASE}/Users/u-1")))
        .and(body_json(json!({
            "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
            "active": true,
            "roles": ["ADMIN"]
        })))
        .respond_with(json(200, user_json()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("{BASE}/Users/u-2")))
        .and(body_json(json!({
            "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
            "active": false
        })))
        .respond_with(json(
            200,
            json!({
                "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
                "id": "u-2", "userName": "bob@example.com",
                "name": {"formatted": null},
                "emails": [{"primary": true, "value": "bob@example.com", "type": "work"}],
                "active": false,
                "meta": {"resourceType": "User"}
            }),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let user = client
        .scim
        .replace_user(
            "u-1",
            &ReplaceScimUserRequest {
                active: Some(true),
                roles: Some(vec!["ADMIN".into()]),
                ..ReplaceScimUserRequest::new()
            },
        )
        .await
        .unwrap();
    assert_eq!(user.user_name, "ada@example.com");
    assert_eq!(user.display_name.as_deref(), Some("Ada Lovelace"));
    assert_eq!(user.active, Some(true));
    assert_eq!(user.name.formatted.as_deref(), Some("Ada Lovelace"));
    assert_eq!(user.emails[0].value, "ada@example.com");

    let removed = client
        .scim
        .replace_user(
            "u-2",
            &ReplaceScimUserRequest {
                active: Some(false),
                ..ReplaceScimUserRequest::new()
            },
        )
        .await
        .unwrap();
    assert_eq!(removed.active, Some(false));
    assert_eq!(removed.display_name, None);
    assert_eq!(removed.name.formatted, None);
}

/// Servers older than the 2026-12-08 spec answer `PUT` without `name`,
/// `emails`, `displayName` and `active`.
#[tokio::test]
async fn replace_user_parses_the_summary_of_older_servers() {
    let (client, server) = test_client().await;
    Mock::given(method("PUT"))
        .and(path(format!("{BASE}/Users/u-1")))
        .respond_with(json(
            200,
            json!({
                "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
                "id": "u-1", "userName": "ada@example.com",
                "meta": {"resourceType": "User", "created": null, "lastModified": null}
            }),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let user = client
        .scim
        .replace_user("u-1", &ReplaceScimUserRequest::new())
        .await
        .unwrap();
    assert_eq!(user.user_name, "ada@example.com");
    assert_eq!(user.active, None);
    assert_eq!(user.display_name, None);
    assert_eq!(user.name.formatted, None);
    assert!(user.emails.is_empty());
}

#[tokio::test]
async fn patch_user_sets_the_role_and_returns_the_user() {
    let (client, server) = test_client().await;
    Mock::given(method("PATCH"))
        .and(path(format!("{BASE}/Users/u-1")))
        .and(body_json(json!({
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
            "Operations": [{"op": "replace", "path": "roles", "value": ["MEMBER"]}]
        })))
        .respond_with(json(200, user_json()))
        .expect(1)
        .mount(&server)
        .await;

    let user = client
        .scim
        .patch_user(
            "u-1",
            &ScimPatchRequest::new(vec![ScimPatchOperation {
                op: "replace".into(),
                path: Some("roles".into()),
                value: Some(json!(["MEMBER"])),
            }]),
        )
        .await
        .unwrap()
        .expect("a 200 response carries the user");
    assert_eq!(user.id, "u-1");
    assert_eq!(user.active, Some(true));
}

/// `active: false` removes the user, and the server answers 204 No Content.
#[tokio::test]
async fn patch_user_deactivation_returns_none_on_204() {
    let (client, server) = test_client().await;
    Mock::given(method("PATCH"))
        .and(path(format!("{BASE}/Users/u-1")))
        .and(body_json(json!({
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
            "Operations": [{"op": "replace", "path": "active", "value": false}]
        })))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;

    let user = client
        .scim
        .patch_user(
            "u-1",
            &ScimPatchRequest::new(vec![ScimPatchOperation {
                op: "replace".into(),
                path: Some("active".into()),
                value: Some(json!(false)),
            }]),
        )
        .await
        .unwrap();
    assert!(user.is_none());
}

#[tokio::test]
async fn list_groups_with_excluded_members() {
    let (client, server) = test_client().await;
    let mut group = group_json();
    group.as_object_mut().unwrap().remove("members");
    Mock::given(method("GET"))
        .and(path(format!("{BASE}/Groups")))
        .respond_with(json(
            200,
            json!({
                "schemas": ["urn:ietf:params:scim:api:messages:2.0:ListResponse"],
                "totalResults": 1, "startIndex": 1, "itemsPerPage": 1,
                "Resources": [group]
            }),
        ))
        .expect(1)
        .mount(&server)
        .await;

    let resp = client
        .scim
        .list_groups(&ListScimGroupsParams {
            filter: Some(r#"displayName eq "Engineering""#.into()),
            excluded_attributes: Some("members".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(resp.resources[0].display_name, "Engineering");
    assert!(resp.resources[0].members.is_none());
    let req = single_request(&server).await;
    assert_eq!(
        query_pairs(&req),
        vec![
            (
                "filter".to_string(),
                r#"displayName eq "Engineering""#.to_string()
            ),
            ("excludedAttributes".to_string(), "members".to_string()),
        ]
    );
}

#[tokio::test]
async fn create_get_replace_patch_delete_group() {
    let (client, server) = test_client().await;
    Mock::given(method("POST"))
        .and(path(format!("{BASE}/Groups")))
        .and(body_json(json!({
            "schemas": ["urn:ietf:params:scim:schemas:core:2.0:Group"],
            "displayName": "Engineering",
            "members": [{"value": "u-1"}]
        })))
        .respond_with(json(200, group_json()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{BASE}/Groups/g-1")))
        .respond_with(json(200, group_json()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("{BASE}/Groups/g-1")))
        .and(query_param("excludedAttributes", "members"))
        .and(body_json(json!({
            "schemas": ["urn:ietf:params:scim:schemas:core:2.0:Group"],
            "displayName": "Platform",
            "externalId": "okta-1"
        })))
        .respond_with(json(200, group_json()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path(format!("{BASE}/Groups/g-1")))
        .and(body_json(json!({
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
            "Operations": [{"op": "add", "path": "members", "value": [{"value": "u-2"}]}]
        })))
        .respond_with(json(200, group_json()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("{BASE}/Groups/g-1")))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;

    let group = client
        .scim
        .create_group(&ScimGroupRequest {
            members: Some(vec![ScimGroupMemberReference {
                value: "u-1".into(),
            }]),
            ..ScimGroupRequest::new("Engineering")
        })
        .await
        .unwrap();
    let member = &group.members.as_ref().unwrap()[0];
    assert_eq!(
        member.r#ref,
        "https://cloud.langfuse.com/api/public/scim/Users/u-1"
    );
    assert_eq!(member.r#type, "User");
    client
        .scim
        .get_group("g-1", &ScimGroupParams::default())
        .await
        .unwrap();
    client
        .scim
        .replace_group(
            "g-1",
            &ScimGroupRequest {
                external_id: Some("okta-1".into()),
                ..ScimGroupRequest::new("Platform")
            },
            &ScimGroupParams {
                excluded_attributes: Some("members".into()),
            },
        )
        .await
        .unwrap();
    client
        .scim
        .patch_group(
            "g-1",
            &ScimPatchRequest::new(vec![ScimPatchOperation {
                op: "add".into(),
                path: Some("members".into()),
                value: Some(json!([{"value": "u-2"}])),
            }]),
            &ScimGroupParams::default(),
        )
        .await
        .unwrap();
    client.scim.delete_group("g-1").await.unwrap();
}
