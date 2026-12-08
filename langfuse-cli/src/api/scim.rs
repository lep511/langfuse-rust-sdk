//! `langfuse api scim` (organization-scoped key).

use clap::Args;
use langfuse_rust_sdk::api::scim::{ListScimGroupsParams, ListScimUsersParams, ScimGroupParams};

use crate::args::JsonBody;
use crate::error::Result;
use crate::operation::{Context, HttpMethod, Operation, OperationMeta, PreparedRequest};

path_op! {
    GetServiceProviderConfig {}
    meta = OperationMeta::new(
        "scim", "get-service-provider-config", "scim_getServiceProviderConfig",
        HttpMethod::Get, "/api/public/scim/ServiceProviderConfig",
    );
}

path_op! {
    ListResourceTypes {}
    meta = OperationMeta::new(
        "scim", "list-resource-types", "scim_getResourceTypes",
        HttpMethod::Get, "/api/public/scim/ResourceTypes",
    );
}

path_op! {
    ListSchemas {}
    meta = OperationMeta::new(
        "scim", "list-schemas", "scim_getSchemas",
        HttpMethod::Get, "/api/public/scim/Schemas",
    );
}

#[derive(Debug, Args)]
#[command(next_help_heading = "Query")]
pub struct ListUsers {
    /// SCIM filter expression, e.g. userName eq "ada@example.com"
    #[arg(long)]
    filter: Option<String>,
    /// 1-based index of the first result [server default: 1]
    #[arg(long, value_name = "N")]
    start_index: Option<i64>,
    /// Maximum results [server default: 100]
    #[arg(long, value_name = "N")]
    count: Option<i64>,
}

impl Operation for ListUsers {
    const META: OperationMeta = OperationMeta::new(
        "scim",
        "list-users",
        "scim_listUsers",
        HttpMethod::Get,
        "/api/public/scim/Users",
    );

    fn prepare(&self, _ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        PreparedRequest::new(&Self::META).query(&ListScimUsersParams {
            filter: self.filter.clone(),
            start_index: self.start_index,
            count: self.count,
        })
    }
}

json_op! {
    CreateUser {}
    meta = OperationMeta::new(
        "scim", "create-user", "scim_createUser",
        HttpMethod::Post, "/api/public/scim/Users",
    );
}

path_op! {
    GetUser {
        /// The user ID
        user_id => "userId",
    }
    meta = OperationMeta::new(
        "scim", "get-user", "scim_getUser",
        HttpMethod::Get, "/api/public/scim/Users/{userId}",
    );
}

path_op! {
    DeleteUser {
        /// The user ID
        user_id => "userId",
    }
    meta = OperationMeta::new(
        "scim", "delete-user", "scim_deleteUser",
        HttpMethod::Delete, "/api/public/scim/Users/{userId}",
    );
}

json_op! {
    ReplaceUser {
        /// The user ID
        user_id => "userId",
    }
    meta = OperationMeta::new(
        "scim", "replace-user", "scim_replaceUser",
        HttpMethod::Put, "/api/public/scim/Users/{userId}",
    );
}

json_op! {
    UpdateUser {
        /// The user ID
        user_id => "userId",
    }
    meta = OperationMeta::new(
        "scim", "update-user", "scim_patchUser",
        HttpMethod::Patch, "/api/public/scim/Users/{userId}",
    );
}

/// `--excluded-attributes` of the group endpoints.
#[derive(Debug, Args)]
#[command(next_help_heading = "Query")]
struct GroupQuery {
    /// Comma-separated attributes to leave out of the response; `members` omits the members
    #[arg(long, value_name = "ATTRIBUTES")]
    excluded_attributes: Option<String>,
}

impl GroupQuery {
    fn params(&self) -> ScimGroupParams {
        ScimGroupParams {
            excluded_attributes: self.excluded_attributes.clone(),
        }
    }
}

#[derive(Debug, Args)]
#[command(next_help_heading = "Query")]
pub struct ListGroups {
    /// SCIM filter expression: displayName eq "value" or externalId eq "value"
    #[arg(long)]
    filter: Option<String>,
    /// 1-based index of the first result [server default: 1]
    #[arg(long, value_name = "N")]
    start_index: Option<i64>,
    /// Maximum results [server default and maximum: 100]
    #[arg(long, value_name = "N")]
    count: Option<i64>,
    /// Comma-separated attributes to leave out of the response; `members` omits the members
    #[arg(long, value_name = "ATTRIBUTES")]
    excluded_attributes: Option<String>,
}

impl Operation for ListGroups {
    const META: OperationMeta = OperationMeta::new(
        "scim",
        "list-groups",
        "scim_listGroups",
        HttpMethod::Get,
        "/api/public/scim/Groups",
    );

    fn prepare(&self, _ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        PreparedRequest::new(&Self::META).query(&ListScimGroupsParams {
            filter: self.filter.clone(),
            start_index: self.start_index,
            count: self.count,
            excluded_attributes: self.excluded_attributes.clone(),
        })
    }
}

json_op! {
    CreateGroup {}
    meta = OperationMeta::new(
        "scim", "create-group", "scim_createGroup",
        HttpMethod::Post, "/api/public/scim/Groups",
    );
}

#[derive(Debug, Args)]
pub struct GetGroup {
    /// The group ID
    group_id: String,
    #[command(flatten)]
    query: GroupQuery,
}

impl Operation for GetGroup {
    const META: OperationMeta = OperationMeta::new(
        "scim",
        "get-group",
        "scim_getGroup",
        HttpMethod::Get,
        "/api/public/scim/Groups/{groupId}",
    );

    fn prepare(&self, _ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        PreparedRequest::new(&Self::META)
            .path_param("groupId", &self.group_id)
            .query(&self.query.params())
    }
}

#[derive(Debug, Args)]
pub struct ReplaceGroup {
    /// The group ID
    group_id: String,
    #[command(flatten)]
    query: GroupQuery,
    #[command(flatten)]
    body: JsonBody,
}

impl Operation for ReplaceGroup {
    const META: OperationMeta = OperationMeta::new(
        "scim",
        "replace-group",
        "scim_replaceGroup",
        HttpMethod::Put,
        "/api/public/scim/Groups/{groupId}",
    )
    .json_only();

    fn prepare(&self, ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        PreparedRequest::new(&Self::META)
            .path_param("groupId", &self.group_id)
            .body(self.body.read(ctx)?)
            .query(&self.query.params())
    }
}

#[derive(Debug, Args)]
pub struct UpdateGroup {
    /// The group ID
    group_id: String,
    #[command(flatten)]
    query: GroupQuery,
    #[command(flatten)]
    body: JsonBody,
}

impl Operation for UpdateGroup {
    const META: OperationMeta = OperationMeta::new(
        "scim",
        "update-group",
        "scim_patchGroup",
        HttpMethod::Patch,
        "/api/public/scim/Groups/{groupId}",
    )
    .json_only();

    fn prepare(&self, ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        PreparedRequest::new(&Self::META)
            .path_param("groupId", &self.group_id)
            .body(self.body.read(ctx)?)
            .query(&self.query.params())
    }
}

const _: () = {
    assert!(<GetGroup as Operation>::META.has_path_parameter("groupId"));
    assert!(<ReplaceGroup as Operation>::META.has_path_parameter("groupId"));
    assert!(<UpdateGroup as Operation>::META.has_path_parameter("groupId"));
};

path_op! {
    DeleteGroup {
        /// The group ID
        group_id => "groupId",
    }
    meta = OperationMeta::new(
        "scim", "delete-group", "scim_deleteGroup",
        HttpMethod::Delete, "/api/public/scim/Groups/{groupId}",
    );
}

resource! {
    pub enum Command {
        /// Get the SCIM service provider configuration
        GetServiceProviderConfig(GetServiceProviderConfig),
        /// Get the SCIM resource types
        ListResourceTypes(ListResourceTypes),
        /// Get the SCIM schemas
        ListSchemas(ListSchemas),
        /// List the organization's users
        ListUsers(ListUsers),
        /// Create a user in the organization
        #[command(after_help = "Body fields: userName (the email, required), name ({givenName, \
            familyName, formatted}, required), emails, active, password (ignored).\n\nExample:\n  \
            langfuse api scim create-user --body-json \
            '{\"userName\":\"ada@example.com\",\"name\":{\"formatted\":\"Ada\"}}'")]
        CreateUser(CreateUser),
        /// Get a user
        GetUser(GetUser),
        /// Set a user's organization membership (active) and role (roles)
        #[command(after_help = "Body fields: schemas (required, must include \
            urn:ietf:params:scim:schemas:core:2.0:User), active (true adds the user to the \
            organization, false removes them), roles (only the first entry is used: OWNER, ADMIN, \
            MEMBER, VIEWER, NONE or AI_GATEWAY). Without roles, an existing membership keeps its \
            role and a new one gets NONE; roles without active updates an existing member. The \
            response's active is false when the user was removed.\n\nExample:\n  langfuse api scim \
            replace-user <USER_ID> --body-json \
            '{\"schemas\":[\"urn:ietf:params:scim:schemas:core:2.0:User\"],\"active\":true,\"roles\":[\"MEMBER\"]}'")]
        ReplaceUser(ReplaceUser),
        /// Update a user's organization membership with a SCIM PatchOp
        #[command(after_help = "Body fields: schemas (required, \
            urn:ietf:params:scim:api:messages:2.0:PatchOp), Operations (required). The server acts \
            on active and roles in add or replace operations, with a path or a pathless object \
            value; other attributes and remove operations are ignored. active: true adds the user \
            (with the NONE role if they are not a member yet), roles sets the role, and active: \
            false removes the user and answers 204 without a body.\n\nExample:\n  langfuse api scim \
            update-user <USER_ID> --body-json \
            '{\"schemas\":[\"urn:ietf:params:scim:api:messages:2.0:PatchOp\"],\"Operations\":[{\"op\":\"replace\",\"path\":\"active\",\"value\":false}]}'")]
        UpdateUser(UpdateUser),
        /// Remove a user from the organization (the user entity is kept)
        DeleteUser(DeleteUser),
        /// List the organization's groups
        ListGroups(ListGroups),
        /// Create a group in the organization
        #[command(after_help = "Body fields: displayName (required), externalId, members \
            ([{value: <userId>}]), schemas.\n\nExample:\n  langfuse api scim create-group \
            --body-json '{\"displayName\":\"Engineering\",\"members\":[{\"value\":\"<USER_ID>\"}]}'")]
        CreateGroup(CreateGroup),
        /// Get a group
        GetGroup(GetGroup),
        /// Replace a group's display name, external ID and members (members not listed are
        /// removed from the group)
        #[command(after_help = "Body fields: displayName (required), externalId, members \
            ([{value: <userId>}]), schemas.")]
        ReplaceGroup(ReplaceGroup),
        /// Update a group with a SCIM PatchOp: add, remove and replace on members, displayName
        /// and externalId
        #[command(after_help = "Body fields: schemas (required, \
            urn:ietf:params:scim:api:messages:2.0:PatchOp), Operations (required).\n\nExample:\n  \
            langfuse api scim update-group <GROUP_ID> --body-json \
            '{\"schemas\":[\"urn:ietf:params:scim:api:messages:2.0:PatchOp\"],\"Operations\":[{\"op\":\"add\",\"path\":\"members\",\"value\":[{\"value\":\"<USER_ID>\"}]}]}'")]
        UpdateGroup(UpdateGroup),
        /// Delete a group from the organization
        DeleteGroup(DeleteGroup),
    }
}
