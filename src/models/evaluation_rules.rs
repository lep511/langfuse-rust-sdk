//! Evaluation rule request and response types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize, Serializer};

use super::evaluation_common::{
    Creator, EvaluationRuleReadFilter, PromptVariableMapping, PromptVariableMappingInput,
};

/// A live evaluation rule: which observations or traces are scored, by which
/// evaluators, how often, and how prompt variables are populated.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvaluationRule {
    pub id: String,
    pub name: String,
    pub created_by: Option<Creator>,
    pub enabled: bool,
    /// What the rule evaluates:
    /// - `observation`: each matching observation, including experiment observations;
    /// - `trace`: the messages of each matching trace, read through the
    ///   [`Threads`](super::evaluation_common::PromptVariableMappingSource::Threads)
    ///   mapping source;
    /// - `legacy_trace` and `legacy_dataset`: legacy rules, read-only apart from
    ///   deactivation and deletion.
    ///
    /// `None` from servers older than the 2026-12-08 spec, which only have
    /// observation rules besides the legacy ones.
    pub target: Option<String>,
    /// Fraction of matching observations (traces for trace rules) evaluated,
    /// between 0 and 1.
    pub sampling: f64,
    pub filter: Vec<EvaluationRuleReadFilter>,
    pub evaluator_assignments: Vec<EvaluatorAssignment>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvaluatorAssignment {
    pub evaluator_id: String,
    pub variable_mapping: Option<Vec<PromptVariableMapping>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvaluationRuleEvaluatorAssignmentInput {
    /// The rule always uses the latest version of the evaluator.
    pub evaluator_id: String,
    /// One mapping per evaluator variable (LLM-as-a-judge evaluators only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variable_mapping: Option<Vec<PromptVariableMappingInput>>,
}

/// Body of `POST /api/public/v2/evaluation-rules`.
///
/// Trace rules ([`EvaluationRuleTarget::Trace`]) accept only some filter
/// columns and operators (see [`EvaluationRuleFilter`]), and each of their
/// `llm_as_judge` and `decision_model` evaluators must read only the
/// [`Threads`](super::evaluation_common::PromptVariableMappingSource::Threads)
/// source, through the evaluator's default mapping or a rule-specific
/// `variable_mapping`: Langfuse does not fill one in. Observation rules reject
/// `threads` mappings. Both mistakes are rejected with 400. Deployments running
/// `LANGFUSE_MIGRATION_V4_WRITE_MODE=legacy` answer 403 to a trace rule.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateEvaluationRuleRequest {
    pub name: String,
    /// An enabled rule needs at least one evaluator assignment.
    pub enabled: bool,
    /// What the rule evaluates. Omit for an observation rule. Cannot be
    /// changed after creation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<EvaluationRuleTarget>,
    /// Omit to evaluate every matching observation (or trace, for trace rules).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampling: Option<f64>,
    /// Omit to match every incoming observation (or trace, for trace rules).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<Vec<EvaluationRuleFilter>>,
    pub evaluator_assignments: Vec<EvaluationRuleEvaluatorAssignmentInput>,
}

/// What a new evaluation rule evaluates ([`CreateEvaluationRuleRequest::target`]).
/// Legacy rules cannot be created, so this is narrower than
/// [`EvaluationRule::target`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EvaluationRuleTarget {
    /// Each matching observation, including experiment observations (the default).
    Observation,
    /// The messages of each matching trace, read through the
    /// [`Threads`](super::evaluation_common::PromptVariableMappingSource::Threads)
    /// mapping source. The rule evaluates a whole trace when one of its
    /// observations satisfies every filter.
    Trace,
}

/// Body of `PATCH /api/public/v2/evaluation-rules/{id}`. Set at least one field.
/// The rule's `target` cannot be changed.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateEvaluationRuleRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampling: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<Vec<EvaluationRuleFilter>>,
    /// Replaces the whole assignment list; an empty list disables the rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evaluator_assignments: Option<Vec<EvaluationRuleEvaluatorAssignmentInput>>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeletedEvaluationRule {
    pub id: String,
}

/// One filter condition of an evaluation rule (spec `EvaluationRuleFilter`,
/// discriminated by `type`). All conditions must match for the rule to run.
///
/// Trace rules evaluate a whole trace when one of its observations satisfies
/// every filter. They accept only the columns `traceName`, `userId`,
/// `sessionId`, `tags`, `metadata`, `name`, `type`, `environment`, `version`,
/// `release`, `level`, `statusMessage`, `providedModelName`, `promptName` and
/// `isRootObservation`, and reject the negated operators (`does not contain`,
/// `none of`, `is not set`, `<>`) with 400.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type")]
pub enum EvaluationRuleFilter {
    #[serde(rename = "datetime")]
    DateTime {
        column: String,
        operator: NumberFilterOperator,
        value: DateTime<Utc>,
    },
    #[serde(rename = "string")]
    String {
        column: String,
        operator: StringFilterOperator,
        value: String,
    },
    #[serde(rename = "number")]
    Number {
        column: String,
        operator: NumberFilterOperator,
        value: f64,
    },
    #[serde(rename = "stringOptions")]
    StringOptions {
        column: String,
        operator: OptionsFilterOperator,
        value: Vec<String>,
    },
    #[serde(rename = "categoryOptions")]
    CategoryOptions {
        column: String,
        key: String,
        operator: OptionsFilterOperator,
        value: Vec<String>,
    },
    #[serde(rename = "arrayOptions")]
    ArrayOptions {
        column: String,
        operator: ArrayOptionsFilterOperator,
        value: Vec<String>,
    },
    /// Use `is set` / `is not set` with an empty `value` to test key presence.
    #[serde(rename = "stringObject")]
    StringObject {
        column: String,
        key: String,
        operator: StringObjectFilterOperator,
        value: String,
    },
    #[serde(rename = "numberObject")]
    NumberObject {
        column: String,
        key: String,
        operator: NumberFilterOperator,
        value: f64,
    },
    #[serde(rename = "boolean")]
    Boolean {
        column: String,
        operator: BooleanFilterOperator,
        value: bool,
    },
    #[serde(rename = "null")]
    Null {
        column: String,
        operator: NullFilterOperator,
        value: EmptyValue,
    },
}

/// The empty-string placeholder value of `null` filters. The API no longer
/// requires it (a missing `value` defaults to `""`); the SDK keeps sending
/// it, as servers older than that change expect.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EmptyValue;

impl Serialize for EmptyValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str("")
    }
}

/// Operator of `string` filters. Trace rules reject `DoesNotContain`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum StringFilterOperator {
    #[serde(rename = "=")]
    Equals,
    #[serde(rename = "contains")]
    Contains,
    #[serde(rename = "does not contain")]
    DoesNotContain,
    #[serde(rename = "starts with")]
    StartsWith,
    #[serde(rename = "ends with")]
    EndsWith,
    #[serde(rename = "is not empty")]
    IsNotEmpty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum StringObjectFilterOperator {
    #[serde(rename = "=")]
    Equals,
    #[serde(rename = "contains")]
    Contains,
    #[serde(rename = "does not contain")]
    DoesNotContain,
    #[serde(rename = "starts with")]
    StartsWith,
    #[serde(rename = "ends with")]
    EndsWith,
    #[serde(rename = "is set")]
    IsSet,
    #[serde(rename = "is not set")]
    IsNotSet,
}

/// Comparison operator for `number`, `numberObject` and `datetime` filters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum NumberFilterOperator {
    #[serde(rename = "=")]
    Equals,
    #[serde(rename = ">")]
    GreaterThan,
    #[serde(rename = "<")]
    LessThan,
    #[serde(rename = ">=")]
    GreaterThanOrEqual,
    #[serde(rename = "<=")]
    LessThanOrEqual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum OptionsFilterOperator {
    #[serde(rename = "any of")]
    AnyOf,
    #[serde(rename = "none of")]
    NoneOf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ArrayOptionsFilterOperator {
    #[serde(rename = "any of")]
    AnyOf,
    #[serde(rename = "none of")]
    NoneOf,
    #[serde(rename = "all of")]
    AllOf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum BooleanFilterOperator {
    #[serde(rename = "=")]
    Equals,
    #[serde(rename = "<>")]
    NotEquals,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum NullFilterOperator {
    #[serde(rename = "is null")]
    IsNull,
    #[serde(rename = "is not null")]
    IsNotNull,
}
