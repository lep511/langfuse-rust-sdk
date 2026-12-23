//! Request and response model structs derived from the Langfuse OpenAPI spec.
//!
//! Field names mirror the JSON wire format (via `serde(rename_all = "camelCase")`).
//! Optional or nullable spec fields are represented as `Option<T>`.
#![allow(missing_docs)]

#[macro_use]
mod macros;

pub mod annotation_queues;
pub mod audit_log_export;
pub mod blob_storage_integrations;
pub mod comments;
pub mod dataset_items;
pub mod datasets;
pub mod enums;
pub mod evaluation_common;
pub mod evaluation_rules;
pub mod evaluators;
pub mod experiments;
pub mod feedback;
pub mod health;
pub mod ingestion;
pub mod llm_connections;
pub mod media;
pub mod metrics;
pub mod models_api;
pub mod observations;
pub mod organization_models;
pub mod organizations;
pub mod projects;
pub mod prompts;
pub mod scim;
pub mod score_configs;
pub mod scores;
pub mod skills;
pub mod traces;
#[cfg(feature = "unstable")]
pub mod unstable_billable_units;
#[cfg(feature = "unstable")]
pub mod unstable_common;
#[cfg(feature = "unstable")]
pub mod unstable_dashboard_widgets;
#[cfg(feature = "unstable")]
pub mod unstable_dashboards;
#[cfg(feature = "unstable")]
pub mod unstable_topics;
