//! Audit log export types.
//!
//! The export reuses the storage settings of the
//! [blob storage integrations](super::blob_storage_integrations).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::blob_storage_integrations::{
    BlobStorageExportFrequency, BlobStorageExportMode, BlobStorageIntegrationAuthType,
    BlobStorageIntegrationFileType, BlobStorageIntegrationType, BlobStorageSyncStatus,
};

wire_enum!(
    /// Optional column group of the audit log export. The core columns (event
    /// id, time, organization, project, actor, resource, action and outcome)
    /// are always exported.
    AuditLogExportFieldGroup, "snake_case", {
    /// The `before` and `after` snapshots of changed resources.
    AuditSnapshots,
    /// The query parameters and result count of read and access events, and the
    /// resource references of access events and bulk changes.
    AuditQueryDetails,
});

/// Body of `PUT /api/public/organizations/audit-log-export` (create or update).
///
/// With `auth_type` `ROLE_ARN`, the first save generates the external ID and
/// stores the export with `enabled: false`: add the trust policy for the
/// returned `cross_account_role_arn` and `external_id` to your role, then
/// update the export with `enabled: true`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertAuditLogExportRequest {
    pub r#type: BlobStorageIntegrationType,
    /// For `AZURE_BLOB_STORAGE`, a valid Azure container name.
    pub bucket_name: String,
    /// Required for `S3_COMPATIBLE`; ignored for `GOOGLE_CLOUD_STORAGE`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,
    /// Use `auto` for `GOOGLE_CLOUD_STORAGE`.
    pub region: String,
    /// `ROLE_ARN` needs type `S3`, a concrete region and `role_arn`, without
    /// access keys. When omitted, `ROLE_ARN` applies to type `S3` if the request
    /// sends `role_arn` or the export already uses it, unless the request sends
    /// access keys; otherwise `ACCESS_KEYS` applies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_type: Option<BlobStorageIntegrationAuthType>,
    /// IAM role Langfuse assumes with `ROLE_ARN`. Omit on update to keep the stored one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_arn: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_key_id: Option<String>,
    /// Omit on update to keep the stored secret (unless the type changes between
    /// `GOOGLE_CLOUD_STORAGE` and another type). For `GOOGLE_CLOUD_STORAGE`, a
    /// service account JSON key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret_access_key: Option<String>,
    /// Must end with `/`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    pub export_frequency: BlobStorageExportFrequency,
    pub enabled: bool,
    pub force_path_style: bool,
    pub file_type: BlobStorageIntegrationFileType,
    pub export_mode: BlobStorageExportMode,
    /// Required when `export_mode` is `FROM_CUSTOM_DATE`; not in the future.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub export_start_date: Option<DateTime<Utc>>,
    /// Server default `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compressed: Option<bool>,
    /// Optional column groups. When omitted, a new export gets every group and
    /// an update keeps the stored ones.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub export_field_groups: Option<Vec<AuditLogExportFieldGroup>>,
}

impl UpsertAuditLogExportRequest {
    /// A request with only the required fields set.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        r#type: BlobStorageIntegrationType,
        bucket_name: impl Into<String>,
        region: impl Into<String>,
        export_frequency: BlobStorageExportFrequency,
        enabled: bool,
        force_path_style: bool,
        file_type: BlobStorageIntegrationFileType,
        export_mode: BlobStorageExportMode,
    ) -> Self {
        Self {
            r#type,
            bucket_name: bucket_name.into(),
            endpoint: None,
            region: region.into(),
            auth_type: None,
            role_arn: None,
            access_key_id: None,
            secret_access_key: None,
            prefix: None,
            export_frequency,
            enabled,
            force_path_style,
            file_type,
            export_mode,
            export_start_date: None,
            compressed: None,
            export_field_groups: None,
        }
    }
}

/// The audit log export of an organization.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditLogExportResponse {
    pub id: String,
    pub org_id: String,
    pub r#type: BlobStorageIntegrationType,
    pub bucket_name: String,
    pub endpoint: Option<String>,
    pub region: String,
    pub auth_type: BlobStorageIntegrationAuthType,
    pub access_key_id: Option<String>,
    /// May be set while `auth_type` is `ACCESS_KEYS` if the export used `ROLE_ARN` before.
    pub role_arn: Option<String>,
    /// External ID to require in the role's trust policy; set once `ROLE_ARN` is used.
    pub external_id: Option<String>,
    /// Langfuse role that `role_arn` must trust; `None` when the deployment or
    /// plan does not support IAM role auth.
    pub cross_account_role_arn: Option<String>,
    pub prefix: String,
    pub export_frequency: BlobStorageExportFrequency,
    pub enabled: bool,
    pub force_path_style: bool,
    pub file_type: BlobStorageIntegrationFileType,
    pub export_mode: BlobStorageExportMode,
    pub export_start_date: Option<DateTime<Utc>>,
    pub compressed: bool,
    /// Optional column groups included in each exported event.
    pub export_field_groups: Vec<AuditLogExportFieldGroup>,
    pub sync_status: BlobStorageSyncStatus,
    pub next_sync_at: Option<DateTime<Utc>>,
    /// End of the last exported time window (exports lag about 20 minutes);
    /// `None` if the export has never run.
    pub last_sync_at: Option<DateTime<Utc>>,
    /// Error of the storage provider if the last export failed.
    pub last_error: Option<String>,
    pub last_error_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
