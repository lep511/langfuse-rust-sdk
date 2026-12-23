//! `langfuse api organizations` (organization-scoped key) and the membership
//! actions shared with `langfuse api projects`. The audit log export actions
//! are in [`audit_log_export`](crate::api::audit_log_export).

use clap::Args;
use langfuse_rust_sdk::api::organizations::GetMembershipsParams;
use langfuse_rust_sdk::models::organizations::{
    DeleteMembershipRequest, MembershipRequest, MembershipRole,
};

use crate::api::audit_log_export::{
    self, DeleteAuditLogExport, GetAuditLogExport, UpsertAuditLogExport,
};
use crate::api::llm_connections::{DeleteOrganization, ListOrganization, UpsertOrganization};
use crate::api::organization_models;
use crate::args::{BodyChannel, required, wire};
use crate::error::Result;
use crate::operation::{Context, HttpMethod, Operation, OperationMeta, PreparedRequest};

const ROLES: &[&str] = &["OWNER", "ADMIN", "MEMBER", "VIEWER"];

/// `--user-id` / `--role` of membership upserts.
#[derive(Debug, Args)]
#[group(id = "body-fields", multiple = true, conflicts_with_all = ["body_json", "body_file"])]
#[command(next_help_heading = "Request body")]
pub struct MembershipFields {
    /// The user
    #[arg(long, required_unless_present_any = ["body_json", "body_file"])]
    user_id: Option<String>,
    /// The role
    #[arg(
        long,
        value_parser = wire::<MembershipRole>(ROLES),
        required_unless_present_any = ["body_json", "body_file"]
    )]
    role: Option<MembershipRole>,
}

/// A membership upsert body.
#[derive(Debug, Args)]
pub struct MembershipBody {
    #[command(flatten)]
    fields: MembershipFields,
    #[command(flatten)]
    body: BodyChannel,
}

impl MembershipBody {
    /// Add the body to `request`.
    pub fn apply(
        &self,
        request: PreparedRequest,
        ctx: &mut Context<'_>,
    ) -> Result<PreparedRequest> {
        if let Some(body) = self.body.read(ctx)? {
            return Ok(request.body(body));
        }
        request.body_from(&MembershipRequest {
            user_id: self.fields.user_id.clone().unwrap_or_default(),
            role: required("role", self.fields.role)?,
        })
    }
}

/// `--user-id` of membership deletions.
#[derive(Debug, Args)]
#[group(id = "body-fields", multiple = true, conflicts_with_all = ["body_json", "body_file"])]
#[command(next_help_heading = "Request body")]
pub struct UserFields {
    /// The user
    #[arg(long, required_unless_present_any = ["body_json", "body_file"])]
    user_id: Option<String>,
}

/// A membership deletion body.
#[derive(Debug, Args)]
pub struct UserBody {
    #[command(flatten)]
    fields: UserFields,
    #[command(flatten)]
    body: BodyChannel,
}

impl UserBody {
    /// Add the body to `request`.
    pub fn apply(
        &self,
        request: PreparedRequest,
        ctx: &mut Context<'_>,
    ) -> Result<PreparedRequest> {
        if let Some(body) = self.body.read(ctx)? {
            return Ok(request.body(body));
        }
        request.body_from(&DeleteMembershipRequest {
            user_id: self.fields.user_id.clone().unwrap_or_default(),
        })
    }
}

#[derive(Debug, Args)]
pub struct ListMemberships {
    /// Only the membership of the user with this email (case-insensitive)
    #[arg(long, help_heading = "Query")]
    email: Option<String>,
}

impl Operation for ListMemberships {
    const META: OperationMeta = OperationMeta::new(
        "organizations",
        "list-memberships",
        "organizations_getOrganizationMemberships",
        HttpMethod::Get,
        "/api/public/organizations/memberships",
    )
    .columns(&["userId", "role", "email", "name"]);

    fn prepare(&self, _ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        PreparedRequest::new(&Self::META).query(&GetMembershipsParams {
            email: self.email.clone(),
        })
    }
}

#[derive(Debug, Args)]
pub struct UpdateMembership {
    #[command(flatten)]
    body: MembershipBody,
}

impl Operation for UpdateMembership {
    const META: OperationMeta = OperationMeta::new(
        "organizations",
        "update-membership",
        "organizations_updateOrganizationMembership",
        HttpMethod::Put,
        "/api/public/organizations/memberships",
    )
    .fields();

    fn prepare(&self, ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        self.body.apply(PreparedRequest::new(&Self::META), ctx)
    }
}

#[derive(Debug, Args)]
pub struct DeleteMembership {
    #[command(flatten)]
    body: UserBody,
}

impl Operation for DeleteMembership {
    const META: OperationMeta = OperationMeta::new(
        "organizations",
        "delete-membership",
        "organizations_deleteOrganizationMembership",
        HttpMethod::Delete,
        "/api/public/organizations/memberships",
    )
    .fields();

    fn prepare(&self, ctx: &mut Context<'_>) -> Result<PreparedRequest> {
        self.body.apply(PreparedRequest::new(&Self::META), ctx)
    }
}

path_op! {
    ListProjects {}
    meta = OperationMeta::new(
        "organizations", "list-projects", "organizations_getOrganizationProjects",
        HttpMethod::Get, "/api/public/organizations/projects",
    )
    .columns(&["id", "name", "retentionDays", "createdAt"]);
}

path_op! {
    ListApiKeys {}
    meta = OperationMeta::new(
        "organizations", "list-api-keys", "organizations_getOrganizationApiKeys",
        HttpMethod::Get, "/api/public/organizations/apiKeys",
    )
    .columns(&["id", "publicKey", "displaySecretKey", "note", "role", "expiresAt", "lastUsedAt"]);
}

resource! {
    pub enum Command {
        /// Get the organization's memberships
        ListMemberships(ListMemberships),
        /// Create or update a membership of the organization
        UpdateMembership(UpdateMembership),
        /// Delete a membership of the organization
        DeleteMembership(DeleteMembership),
        /// Get the organization's projects
        ListProjects(ListProjects),
        /// Get the organization's API keys
        ListApiKeys(ListApiKeys),
        /// Get the organization-level LLM connections
        ListLlmConnections(ListOrganization),
        /// Create or update an organization-level LLM connection (upserted on --provider;
        /// inherited by projects without an override)
        UpsertLlmConnection(UpsertOrganization),
        /// Delete an organization-level LLM connection
        DeleteLlmConnection(DeleteOrganization),
        /// List the organization's model definitions (by default its own; --scope LANGFUSE or
        /// ALL for the ones Langfuse maintains)
        ListModels(organization_models::List),
        /// Create or fully replace the organization's model with this modelName
        #[command(after_help = organization_models::UPSERT_AFTER_HELP)]
        Upsert(organization_models::Upsert),
        /// Get an organization model or one maintained by Langfuse
        GetModel(organization_models::Get),
        /// Delete an organization model (models maintained by Langfuse cannot be deleted)
        DeleteModel(organization_models::Delete),
        /// Get the organization's audit log export (404 when there is none)
        GetAuditLogExport(GetAuditLogExport),
        /// Create or update the organization's audit log export
        #[command(after_help = audit_log_export::UPSERT_AFTER_HELP)]
        UpsertAuditLogExport(UpsertAuditLogExport),
        /// Delete the organization's audit log export (404 when there is none)
        DeleteAuditLogExport(DeleteAuditLogExport),
    }
}
