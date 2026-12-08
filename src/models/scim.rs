//! SCIM 2.0 types. Field names follow SCIM, including the capitalized `Resources`
//! and `Operations`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceProviderConfig {
    pub schemas: Vec<String>,
    pub documentation_uri: String,
    pub patch: ScimFeatureSupport,
    pub bulk: BulkConfig,
    pub filter: FilterConfig,
    pub change_password: ScimFeatureSupport,
    pub sort: ScimFeatureSupport,
    pub etag: ScimFeatureSupport,
    pub authentication_schemes: Vec<AuthenticationScheme>,
    pub meta: ResourceMeta,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScimFeatureSupport {
    pub supported: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkConfig {
    pub supported: bool,
    pub max_operations: i64,
    pub max_payload_size: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterConfig {
    pub supported: bool,
    pub max_results: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceMeta {
    pub resource_type: String,
    pub location: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticationScheme {
    pub name: String,
    pub description: String,
    pub spec_uri: String,
    pub r#type: String,
    pub primary: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceTypesResponse {
    pub schemas: Vec<String>,
    pub total_results: i64,
    #[serde(rename = "Resources")]
    pub resources: Vec<ResourceType>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceType {
    pub schemas: Option<Vec<String>>,
    pub id: String,
    pub name: String,
    pub endpoint: String,
    pub description: String,
    pub schema: String,
    pub schema_extensions: Vec<SchemaExtension>,
    pub meta: ResourceMeta,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SchemaExtension {
    pub schema: String,
    pub required: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SchemasResponse {
    pub schemas: Vec<String>,
    pub total_results: i64,
    #[serde(rename = "Resources")]
    pub resources: Vec<SchemaResource>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SchemaResource {
    pub id: String,
    pub name: String,
    pub description: String,
    /// SCIM attribute definitions, kept as raw JSON.
    pub attributes: Vec<serde_json::Value>,
    pub meta: ResourceMeta,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScimUsersListResponse {
    pub schemas: Vec<String>,
    pub total_results: i64,
    /// 1-based index of the first result.
    pub start_index: i64,
    pub items_per_page: i64,
    #[serde(rename = "Resources")]
    pub resources: Vec<ScimUser>,
}

/// A SCIM user (spec `ScimUser`), also returned by
/// [`replace_user`](crate::api::scim::ScimClient::replace_user) and
/// [`patch_user`](crate::api::scim::ScimClient::patch_user).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScimUser {
    pub schemas: Vec<String>,
    pub id: String,
    pub user_name: String,
    /// The user's name; `None` when the user has none, and from servers older
    /// than the 2026-12-08 spec.
    #[serde(default)]
    pub display_name: Option<String>,
    /// `true` for an organization member; `false` only in the response to a
    /// request that deactivated the user. `None` from servers older than the
    /// 2026-12-08 spec.
    #[serde(default)]
    pub active: Option<bool>,
    /// Empty in the `PUT` response of servers older than the 2026-12-08 spec.
    #[serde(default)]
    pub name: ScimName,
    /// Empty in the `PUT` response of servers older than the 2026-12-08 spec.
    #[serde(default)]
    pub emails: Vec<ScimEmail>,
    pub meta: UserMeta,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserMeta {
    pub resource_type: String,
    /// Timestamp string as returned by the server.
    pub created: Option<String>,
    pub last_modified: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScimName {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub formatted: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScimEmail {
    pub primary: bool,
    pub value: String,
    pub r#type: String,
}

/// Body of `POST /api/public/scim/Users`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateScimUserRequest {
    /// The user's email address.
    pub user_name: String,
    pub name: ScimName,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emails: Option<Vec<ScimEmail>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Deprecated and ignored by the server; accepted for identity-provider compatibility.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
}

/// Body of `PUT /api/public/scim/Users/{userId}`: the user's organization
/// membership and role.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplaceScimUserRequest {
    /// Must include [`SCIM_USER_SCHEMA`].
    pub schemas: Vec<String>,
    /// Whether the user should be a member of the organization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Organization role; only the first entry is used. One of `OWNER`, `ADMIN`,
    /// `MEMBER`, `VIEWER`, `NONE`, `AI_GATEWAY`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<String>>,
}

impl ReplaceScimUserRequest {
    /// A request with `schemas` set to [`SCIM_USER_SCHEMA`].
    pub fn new() -> Self {
        Self {
            schemas: vec![SCIM_USER_SCHEMA.to_string()],
            active: None,
            roles: None,
        }
    }
}

impl Default for ReplaceScimUserRequest {
    fn default() -> Self {
        Self::new()
    }
}

/// Schema URN of a SCIM user resource.
pub const SCIM_USER_SCHEMA: &str = "urn:ietf:params:scim:schemas:core:2.0:User";
/// Schema URN of a SCIM group resource.
pub const SCIM_GROUP_SCHEMA: &str = "urn:ietf:params:scim:schemas:core:2.0:Group";
/// Schema URN of a SCIM PATCH request.
pub const SCIM_PATCH_OP_SCHEMA: &str = "urn:ietf:params:scim:api:messages:2.0:PatchOp";

/// Body of the SCIM PATCH endpoints (spec `ScimPatchRequest`).
#[derive(Debug, Clone, Serialize)]
pub struct ScimPatchRequest {
    pub schemas: Vec<String>,
    #[serde(rename = "Operations")]
    pub operations: Vec<ScimPatchOperation>,
}

impl ScimPatchRequest {
    /// A request with `schemas` set to [`SCIM_PATCH_OP_SCHEMA`].
    pub fn new(operations: Vec<ScimPatchOperation>) -> Self {
        Self {
            schemas: vec![SCIM_PATCH_OP_SCHEMA.to_string()],
            operations,
        }
    }
}

/// One operation of a [`ScimPatchRequest`] (spec `ScimPatchOperation`).
#[derive(Debug, Clone, Serialize)]
pub struct ScimPatchOperation {
    /// `add`, `remove` or `replace`.
    pub op: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<serde_json::Value>,
}

/// Body of `POST /api/public/scim/Groups` and `PUT /api/public/scim/Groups/{groupId}`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScimGroupRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schemas: Option<Vec<String>>,
    pub display_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members: Option<Vec<ScimGroupMemberReference>>,
}

impl ScimGroupRequest {
    /// A request with `schemas` set to [`SCIM_GROUP_SCHEMA`].
    pub fn new(display_name: impl Into<String>) -> Self {
        Self {
            schemas: Some(vec![SCIM_GROUP_SCHEMA.to_string()]),
            display_name: display_name.into(),
            external_id: None,
            members: None,
        }
    }
}

/// A group member to set, by SCIM user ID.
#[derive(Debug, Clone, Serialize)]
pub struct ScimGroupMemberReference {
    pub value: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScimGroup {
    pub schemas: Vec<String>,
    pub id: String,
    pub display_name: String,
    pub external_id: Option<String>,
    /// `None` when the request passed `excludedAttributes=members`.
    pub members: Option<Vec<ScimGroupMember>>,
    pub meta: GroupMeta,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ScimGroupMember {
    /// SCIM user ID.
    pub value: String,
    pub display: Option<String>,
    /// URL of the user resource.
    #[serde(rename = "$ref")]
    pub r#ref: String,
    pub r#type: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupMeta {
    pub resource_type: String,
    /// Timestamp string as returned by the server.
    pub created: String,
    pub last_modified: String,
    pub location: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScimGroupsListResponse {
    pub schemas: Vec<String>,
    pub total_results: i64,
    /// 1-based index of the first result.
    pub start_index: i64,
    pub items_per_page: i64,
    #[serde(rename = "Resources")]
    pub resources: Vec<ScimGroup>,
}
