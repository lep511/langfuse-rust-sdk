mod common;

use common::*;
use langfuse_rust_sdk::LangfuseError;
use langfuse_rust_sdk::models::audit_log_export::*;
use langfuse_rust_sdk::models::blob_storage_integrations::*;
use serde_json::{Value, json};
use wiremock::Mock;
use wiremock::matchers::{body_json, method, path};

const BASE: &str = "/api/public/organizations/audit-log-export";

fn export_json() -> Value {
    json!({
        "id": "ale-1",
        "orgId": "org-1",
        "type": "S3",
        "bucketName": "audit",
        "endpoint": null,
        "region": "eu-west-1",
        "authType": "ROLE_ARN",
        "accessKeyId": null,
        "roleArn": "arn:aws:iam::123456789012:role/langfuse-audit-export",
        "externalId": "ext-1",
        "crossAccountRoleArn": "arn:aws:iam::999:role/langfuse",
        "prefix": "audit/",
        "exportFrequency": "daily",
        "enabled": true,
        "forcePathStyle": false,
        "fileType": "JSONL",
        "exportMode": "FROM_CUSTOM_DATE",
        "exportStartDate": TS,
        "compressed": true,
        "exportFieldGroups": ["audit_snapshots", "audit_query_details"],
        "syncStatus": "up_to_date",
        "nextSyncAt": TS,
        "lastSyncAt": TS,
        "lastError": null,
        "lastErrorAt": null,
        "createdAt": TS,
        "updatedAt": TS
    })
}

#[tokio::test]
async fn get_export() {
    let (client, server) = test_client().await;
    Mock::given(method("GET"))
        .and(path(BASE))
        .respond_with(json(200, export_json()))
        .expect(1)
        .mount(&server)
        .await;

    let export = client.audit_log_export.get().await.unwrap();
    assert_eq!(export.org_id, "org-1");
    assert_eq!(export.r#type, BlobStorageIntegrationType::S3);
    assert_eq!(export.auth_type, BlobStorageIntegrationAuthType::RoleArn);
    assert_eq!(export.external_id.as_deref(), Some("ext-1"));
    assert_eq!(export.export_frequency, BlobStorageExportFrequency::Daily);
    assert_eq!(export.file_type, BlobStorageIntegrationFileType::Jsonl);
    assert_eq!(export.export_mode, BlobStorageExportMode::FromCustomDate);
    assert_eq!(
        export.export_field_groups,
        [
            AuditLogExportFieldGroup::AuditSnapshots,
            AuditLogExportFieldGroup::AuditQueryDetails
        ]
    );
    assert_eq!(export.sync_status, BlobStorageSyncStatus::UpToDate);
    assert!(export.last_sync_at.is_some());
    assert!(export.last_error.is_none());
}

#[tokio::test]
async fn get_export_without_one_is_not_found() {
    let (client, server) = test_client().await;
    Mock::given(method("GET"))
        .and(path(BASE))
        .respond_with(json(404, json!({"message": "Audit log export not found"})))
        .expect(1)
        .mount(&server)
        .await;

    let err = client.audit_log_export.get().await.unwrap_err();
    assert!(matches!(err, LangfuseError::NotFound { .. }), "{err:?}");
}

#[tokio::test]
async fn upsert_export_uses_put() {
    let (client, server) = test_client().await;
    Mock::given(method("PUT"))
        .and(path(BASE))
        .and(body_json(json!({
            "type": "S3",
            "bucketName": "audit",
            "region": "eu-west-1",
            "authType": "ROLE_ARN",
            "roleArn": "arn:aws:iam::123456789012:role/langfuse-audit-export",
            "prefix": "audit/",
            "exportFrequency": "daily",
            "enabled": false,
            "forcePathStyle": false,
            "fileType": "JSONL",
            "exportMode": "FROM_CUSTOM_DATE",
            "exportStartDate": TS,
            "exportFieldGroups": ["audit_snapshots"]
        })))
        .respond_with(json(200, export_json()))
        .expect(1)
        .mount(&server)
        .await;

    let req = UpsertAuditLogExportRequest {
        auth_type: Some(BlobStorageIntegrationAuthType::RoleArn),
        role_arn: Some("arn:aws:iam::123456789012:role/langfuse-audit-export".into()),
        prefix: Some("audit/".into()),
        export_start_date: Some(TS.parse().unwrap()),
        export_field_groups: Some(vec![AuditLogExportFieldGroup::AuditSnapshots]),
        ..UpsertAuditLogExportRequest::new(
            BlobStorageIntegrationType::S3,
            "audit",
            "eu-west-1",
            BlobStorageExportFrequency::Daily,
            false,
            false,
            BlobStorageIntegrationFileType::Jsonl,
            BlobStorageExportMode::FromCustomDate,
        )
    };
    let export = client.audit_log_export.upsert(&req).await.unwrap();
    assert_eq!(export.id, "ale-1");
}

#[tokio::test]
async fn upsert_export_sends_only_the_required_fields() {
    let (client, server) = test_client().await;
    Mock::given(method("PUT"))
        .and(path(BASE))
        .respond_with(json(200, export_json()))
        .expect(1)
        .mount(&server)
        .await;

    let req = UpsertAuditLogExportRequest::new(
        BlobStorageIntegrationType::GoogleCloudStorage,
        "audit",
        "auto",
        BlobStorageExportFrequency::Hourly,
        true,
        false,
        BlobStorageIntegrationFileType::Parquet,
        BlobStorageExportMode::FullHistory,
    );
    client.audit_log_export.upsert(&req).await.unwrap();

    let request = single_request(&server).await;
    assert_eq!(
        common::body_json(&request),
        json!({
            "type": "GOOGLE_CLOUD_STORAGE",
            "bucketName": "audit",
            "region": "auto",
            "exportFrequency": "hourly",
            "enabled": true,
            "forcePathStyle": false,
            "fileType": "PARQUET",
            "exportMode": "FULL_HISTORY"
        })
    );
}

#[tokio::test]
async fn delete_export() {
    let (client, server) = test_client().await;
    Mock::given(method("DELETE"))
        .and(path(BASE))
        .respond_with(json(200, json!({"message": "Audit log export deleted"})))
        .expect(1)
        .mount(&server)
        .await;

    let resp = client.audit_log_export.delete().await.unwrap();
    assert_eq!(resp.message, "Audit log export deleted");
}
