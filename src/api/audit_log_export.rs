//! Audit log export of the organization.

use std::sync::Arc;

use crate::error::LangfuseError;
use crate::http::HttpClient;
use crate::models::audit_log_export::{AuditLogExportResponse, UpsertAuditLogExportRequest};
use crate::models::blob_storage_integrations::BlobStorageIntegrationDeletionResponse;

const BASE: &str = "/api/public/organizations/audit-log-export";

/// The organization's export of audit log events (its own and those of all its
/// projects) to a storage bucket. Every endpoint requires an organization-scoped
/// API key.
#[derive(Clone)]
pub struct AuditLogExportClient {
    pub(crate) http: Arc<HttpClient>,
}

impl AuditLogExportClient {
    /// `GET /api/public/organizations/audit-log-export`. Fails with
    /// [`LangfuseError::NotFound`] when the organization has no export.
    pub async fn get(&self) -> Result<AuditLogExportResponse, LangfuseError> {
        self.http.get(BASE).await
    }

    /// `PUT /api/public/organizations/audit-log-export`: create or update the
    /// export. Requires the audit-logs and scheduled-blob-exports entitlements.
    pub async fn upsert(
        &self,
        req: &UpsertAuditLogExportRequest,
    ) -> Result<AuditLogExportResponse, LangfuseError> {
        self.http.put(BASE, req).await
    }

    /// `DELETE /api/public/organizations/audit-log-export`. Fails with
    /// [`LangfuseError::NotFound`] when the organization has no export.
    pub async fn delete(&self) -> Result<BlobStorageIntegrationDeletionResponse, LangfuseError> {
        self.http.delete_with_response(BASE).await
    }
}
