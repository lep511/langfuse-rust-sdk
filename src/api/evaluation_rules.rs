//! Manage automated evaluation rules.

use std::sync::Arc;

use serde::Serialize;

use crate::error::LangfuseError;
use crate::http::{HttpClient, encode_path_segment};
use crate::models::evaluation_rules::{
    CreateEvaluationRuleRequest, DeletedEvaluationRule, EvaluationRule, UpdateEvaluationRuleRequest,
};
use crate::pagination::{CursorPaginated, Pages, impl_cursor_query, paginate_cursor};

const BASE: &str = "/api/public/v2/evaluation-rules";

/// Query of [`EvaluationRulesClient::list`] (`GET /api/public/v2/evaluation-rules`).
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListEvaluationRulesParams {
    /// `meta.cursor` of the previous page; omit for the first page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// At most 100, server default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Only the rules with this [`EvaluationRule::target`]: `observation`,
    /// `trace`, `legacy_trace` or `legacy_dataset` (any other value is
    /// rejected with 400). Omit to list every rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}

impl_cursor_query!(ListEvaluationRulesParams);

/// Evaluation rules. Error bodies follow
/// [`PublicApiError`](crate::models::evaluation_common::PublicApiError).
#[derive(Clone)]
pub struct EvaluationRulesClient {
    pub(crate) http: Arc<HttpClient>,
}

impl EvaluationRulesClient {
    /// `POST /api/public/v2/evaluation-rules` (201).
    pub async fn create(
        &self,
        req: &CreateEvaluationRuleRequest,
    ) -> Result<EvaluationRule, LangfuseError> {
        self.http.post(BASE, req).await
    }

    /// `GET /api/public/v2/evaluation-rules`, newest first. `limit` defaults to 50 (max 100).
    pub async fn list(
        &self,
        params: &ListEvaluationRulesParams,
    ) -> Result<CursorPaginated<EvaluationRule>, LangfuseError> {
        self.http.get_with_query(BASE, params).await
    }

    /// Lazily stream every page of [`list`](Self::list), following `meta.cursor`;
    /// see [`pagination`](crate::pagination).
    pub fn list_pages(
        &self,
        params: ListEvaluationRulesParams,
    ) -> Pages<'_, CursorPaginated<EvaluationRule>> {
        paginate_cursor(
            params,
            move |params| async move { self.list(&params).await },
        )
    }

    /// `GET /api/public/v2/evaluation-rules/{evaluationRuleId}`
    pub async fn get(&self, rule_id: &str) -> Result<EvaluationRule, LangfuseError> {
        self.http.get(&rule_path(rule_id)).await
    }

    /// `PATCH /api/public/v2/evaluation-rules/{evaluationRuleId}`
    pub async fn update(
        &self,
        rule_id: &str,
        req: &UpdateEvaluationRuleRequest,
    ) -> Result<EvaluationRule, LangfuseError> {
        self.http.patch(&rule_path(rule_id), req).await
    }

    /// `DELETE /api/public/v2/evaluation-rules/{evaluationRuleId}`. Evaluators and
    /// scores already produced are kept.
    pub async fn delete(&self, rule_id: &str) -> Result<DeletedEvaluationRule, LangfuseError> {
        self.http.delete_with_response(&rule_path(rule_id)).await
    }
}

fn rule_path(rule_id: &str) -> String {
    format!("{BASE}/{}", encode_path_segment(rule_id))
}
