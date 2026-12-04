//! Organization-level LLM model definitions. Every endpoint requires an
//! organization-scoped API key.

use std::sync::Arc;

use serde::Serialize;

use crate::error::LangfuseError;
use crate::http::{HttpClient, encode_path_segment};
use crate::models::organization_models::{
    DeleteOrganizationModelResponse, OrganizationModel, OrganizationModelScopeFilter,
    UpsertOrganizationModelRequest,
};
use crate::pagination::{Pages, Paginated, impl_page_query, paginate_pages};

const BASE: &str = "/api/public/organizations/models";

#[derive(Clone)]
pub struct OrganizationModelsClient {
    pub(crate) http: Arc<HttpClient>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListOrganizationModelsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// Maximum 100, server default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Server default [`OrganizationModelScopeFilter::Organization`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<OrganizationModelScopeFilter>,
    /// Case-insensitive substring match on `modelName`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
}

impl_page_query!(ListOrganizationModelsParams);

impl OrganizationModelsClient {
    /// `GET /api/public/organizations/models`
    pub async fn list(
        &self,
        params: &ListOrganizationModelsParams,
    ) -> Result<Paginated<OrganizationModel>, LangfuseError> {
        self.http.get_with_query(BASE, params).await
    }

    /// Lazily stream every page of [`list`](Self::list), following `meta.totalPages`;
    /// see [`pagination`](crate::pagination).
    pub fn list_pages(
        &self,
        params: ListOrganizationModelsParams,
    ) -> Pages<'_, Paginated<OrganizationModel>> {
        paginate_pages(
            params,
            move |params| async move { self.list(&params).await },
        )
    }

    /// `PUT /api/public/organizations/models` (create or update by model name).
    pub async fn upsert(
        &self,
        req: &UpsertOrganizationModelRequest,
    ) -> Result<OrganizationModel, LangfuseError> {
        self.http.put(BASE, req).await
    }

    /// `GET /api/public/organizations/models/{id}`
    pub async fn get(&self, id: &str) -> Result<OrganizationModel, LangfuseError> {
        self.http.get(&model_path(id)).await
    }

    /// `DELETE /api/public/organizations/models/{id}`
    pub async fn delete(&self, id: &str) -> Result<DeleteOrganizationModelResponse, LangfuseError> {
        self.http.delete_with_response(&model_path(id)).await
    }
}

fn model_path(id: &str) -> String {
    format!("{BASE}/{}", encode_path_segment(id))
}
