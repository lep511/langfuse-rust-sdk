//! SCIM 2.0 user and group provisioning.

use std::sync::Arc;

use serde::Serialize;

use crate::error::LangfuseError;
use crate::http::{HttpClient, encode_path_segment};
use crate::models::scim::{
    CreateScimUserRequest, ReplaceScimUserRequest, ResourceTypesResponse, SchemasResponse,
    ScimGroup, ScimGroupRequest, ScimGroupsListResponse, ScimPatchRequest, ScimUser,
    ScimUsersListResponse, ServiceProviderConfig,
};

const BASE: &str = "/api/public/scim";

/// SCIM 2.0 user and group provisioning. Every endpoint requires an organization-scoped API key.
#[derive(Clone)]
pub struct ScimClient {
    pub(crate) http: Arc<HttpClient>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListScimUsersParams {
    /// SCIM filter expression, e.g. `userName eq "ada@example.com"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    /// 1-based index of the first result (default 1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_index: Option<i64>,
    /// Maximum results (default 100).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListScimGroupsParams {
    /// `displayName eq "value"` or `externalId eq "value"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    /// 1-based index of the first result (default 1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_index: Option<i64>,
    /// Maximum results (default and maximum 100).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// Comma-separated attributes to leave out; `members` omits group members.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded_attributes: Option<String>,
}

/// Query of the single-group endpoints.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScimGroupParams {
    /// Comma-separated attributes to leave out; `members` omits group members.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded_attributes: Option<String>,
}

impl ScimClient {
    /// `GET /api/public/scim/ServiceProviderConfig`
    pub async fn get_service_provider_config(
        &self,
    ) -> Result<ServiceProviderConfig, LangfuseError> {
        self.http
            .get(&format!("{BASE}/ServiceProviderConfig"))
            .await
    }

    /// `GET /api/public/scim/ResourceTypes`
    pub async fn get_resource_types(&self) -> Result<ResourceTypesResponse, LangfuseError> {
        self.http.get(&format!("{BASE}/ResourceTypes")).await
    }

    /// `GET /api/public/scim/Schemas`
    pub async fn get_schemas(&self) -> Result<SchemasResponse, LangfuseError> {
        self.http.get(&format!("{BASE}/Schemas")).await
    }

    /// `GET /api/public/scim/Users`
    pub async fn list_users(
        &self,
        params: &ListScimUsersParams,
    ) -> Result<ScimUsersListResponse, LangfuseError> {
        self.http
            .get_with_query(&format!("{BASE}/Users"), params)
            .await
    }

    /// `POST /api/public/scim/Users`
    pub async fn create_user(
        &self,
        req: &CreateScimUserRequest,
    ) -> Result<ScimUser, LangfuseError> {
        self.http.post(&format!("{BASE}/Users"), req).await
    }

    /// `GET /api/public/scim/Users/{userId}`
    pub async fn get_user(&self, user_id: &str) -> Result<ScimUser, LangfuseError> {
        self.http.get(&user_path(user_id)).await
    }

    /// `PUT /api/public/scim/Users/{userId}`: sets the user's organization
    /// membership (`active`) and role.
    ///
    /// The response's [`ScimUser::active`] is `Some(false)` when the request
    /// removed the user from the organization.
    pub async fn replace_user(
        &self,
        user_id: &str,
        req: &ReplaceScimUserRequest,
    ) -> Result<ScimUser, LangfuseError> {
        self.http.put(&user_path(user_id), req).await
    }

    /// `PATCH /api/public/scim/Users/{userId}`: updates the user's
    /// organization membership with a SCIM PatchOp.
    ///
    /// The server acts on `active` and `roles` in `add` or `replace`
    /// operations, set with a `path` or a pathless object `value`; it ignores
    /// other attributes and `remove` operations. `active: true` adds the user
    /// to the organization (with the `NONE` role if they are not a member
    /// yet) and `roles` sets the organization role.
    ///
    /// Returns `None` when the request removed the user (`active: false`):
    /// the server then answers 204 No Content. Servers older than the
    /// 2026-12-08 spec return the user instead.
    pub async fn patch_user(
        &self,
        user_id: &str,
        req: &ScimPatchRequest,
    ) -> Result<Option<ScimUser>, LangfuseError> {
        self.http.patch_optional(&user_path(user_id), req).await
    }

    /// `DELETE /api/public/scim/Users/{userId}`: removes the user from the
    /// organization (the user entity itself is kept).
    pub async fn delete_user(&self, user_id: &str) -> Result<(), LangfuseError> {
        self.http.delete_no_content(&user_path(user_id)).await
    }

    /// `GET /api/public/scim/Groups`
    pub async fn list_groups(
        &self,
        params: &ListScimGroupsParams,
    ) -> Result<ScimGroupsListResponse, LangfuseError> {
        self.http
            .get_with_query(&format!("{BASE}/Groups"), params)
            .await
    }

    /// `POST /api/public/scim/Groups`
    pub async fn create_group(&self, req: &ScimGroupRequest) -> Result<ScimGroup, LangfuseError> {
        self.http.post(&format!("{BASE}/Groups"), req).await
    }

    /// `GET /api/public/scim/Groups/{groupId}`
    pub async fn get_group(
        &self,
        group_id: &str,
        params: &ScimGroupParams,
    ) -> Result<ScimGroup, LangfuseError> {
        self.http
            .get_with_query(&group_path(group_id), params)
            .await
    }

    /// `PUT /api/public/scim/Groups/{groupId}`
    pub async fn replace_group(
        &self,
        group_id: &str,
        req: &ScimGroupRequest,
        params: &ScimGroupParams,
    ) -> Result<ScimGroup, LangfuseError> {
        self.http
            .put_with_query(&group_path(group_id), req, params)
            .await
    }

    /// `PATCH /api/public/scim/Groups/{groupId}`
    pub async fn patch_group(
        &self,
        group_id: &str,
        req: &ScimPatchRequest,
        params: &ScimGroupParams,
    ) -> Result<ScimGroup, LangfuseError> {
        self.http
            .patch_with_query(&group_path(group_id), req, params)
            .await
    }

    /// `DELETE /api/public/scim/Groups/{groupId}`
    pub async fn delete_group(&self, group_id: &str) -> Result<(), LangfuseError> {
        self.http.delete_no_content(&group_path(group_id)).await
    }
}

fn group_path(group_id: &str) -> String {
    format!("{BASE}/Groups/{}", encode_path_segment(group_id))
}

fn user_path(user_id: &str) -> String {
    format!("{BASE}/Users/{}", encode_path_segment(user_id))
}
