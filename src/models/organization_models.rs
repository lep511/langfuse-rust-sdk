//! Organization-level LLM model definitions (`/api/public/organizations/models`).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::models_api::{ModelScope, PricingTier, PricingTierInput};

/// Which definitions `GET /api/public/organizations/models` returns (spec
/// `OrganizationModelScopeFilter`, server default `ORGANIZATION`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OrganizationModelScopeFilter {
    /// Definitions owned by the organization.
    Organization,
    /// Definitions managed by Langfuse.
    Langfuse,
    /// Both.
    All,
}

/// A model definition shared by every project of an organization (spec `OrganizationModel`).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrganizationModel {
    pub id: String,
    pub scope: ModelScope,
    pub model_name: String,
    pub match_pattern: String,
    #[serde(default)]
    pub pricing_tiers: Vec<PricingTier>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Body of `PUT /api/public/organizations/models` (upsert by `model_name`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertOrganizationModelRequest {
    pub model_name: String,
    pub match_pattern: String,
    pub pricing_tiers: Vec<PricingTierInput>,
}

impl UpsertOrganizationModelRequest {
    /// A request with every required field.
    pub fn new(
        model_name: impl Into<String>,
        match_pattern: impl Into<String>,
        pricing_tiers: Vec<PricingTierInput>,
    ) -> Self {
        Self {
            model_name: model_name.into(),
            match_pattern: match_pattern.into(),
            pricing_tiers,
        }
    }
}

/// Response of `DELETE /api/public/organizations/models/{id}`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteOrganizationModelResponse {
    pub message: String,
}
