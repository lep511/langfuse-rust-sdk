//! Dashboard widgets (unstable API, feature `unstable`).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};

use super::unstable_common::DashboardWidgetFilter;

/// Data view of a new or updated widget. The legacy `traces` view cannot be set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DashboardWidgetView {
    Observations,
    ScoresNumeric,
    ScoresBoolean,
    ScoresCategorical,
    BillableUnits,
}

wire_enum!(
    /// Data view of a stored widget; may be the legacy `traces` view.
    DashboardWidgetViewWithLegacy, "kebab-case", {
    Observations,
    ScoresNumeric,
    ScoresBoolean,
    ScoresCategorical,
    BillableUnits,
    Traces,
});

wire_enum!(
    /// Data view of a query of a multi-query widget definition.
    WidgetQueryView, "kebab-case", {
    Observations,
    Traces,
    Scores,
    ScoresNumeric,
    ScoresBoolean,
    ScoresCategorical,
    BillableUnits,
});

wire_enum!(DashboardMultiQueryFormulaFormat, "lowercase", {
    Number,
    Percent,
});

wire_enum!(DashboardMultiQuerySortDirection, "lowercase", {
    Asc,
    Desc,
});

wire_enum!(
    /// Time-series bucket size of a multi-query chart. `Auto` lets the
    /// analytics query choose one and `Dashboard` uses the dashboard's time
    /// interval, both from the time range. `Hour`, `Day`, `Week` and `Month`
    /// fix the bucket size; a range that would need more than 366 buckets is
    /// shown with the next coarser size.
    DashboardTimeBuckets, "lowercase", {
    Auto,
    Dashboard,
    Hour,
    Day,
    Week,
    Month,
});

wire_enum!(DashboardWidgetChartType, "SCREAMING_SNAKE_CASE", {
    LineTimeSeries,
    AreaTimeSeries,
    BarTimeSeries,
    HorizontalBar,
    VerticalBar,
    Pie,
    Number,
    Histogram,
    PivotTable,
});

wire_enum!(DashboardWidgetMetricAggregation, "lowercase", {
    Sum,
    Avg,
    Count,
    Max,
    Min,
    P50,
    P75,
    P90,
    P95,
    P99,
    Histogram,
    Uniq,
});

wire_enum!(DashboardWidgetSortOrder, "UPPERCASE", {
    Asc,
    Desc,
});

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardWidgetDimension {
    pub field: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardWidgetMetric {
    pub measure: String,
    pub agg: DashboardWidgetMetricAggregation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardWidgetDefaultSort {
    pub column: String,
    pub order: DashboardWidgetSortOrder,
}

wire_enum!(DashboardWidgetThresholdOperator, "SCREAMING_SNAKE_CASE", {
    Gt,
    Gte,
    Lt,
    Lte,
    Eq,
    Neq,
});

wire_enum!(
    /// Y axis scale of line, area and vertical bar charts. `Log` draws a
    /// symmetric log axis, so wide ranges stay readable.
    DashboardWidgetYScale, "lowercase", {
    Linear,
    Log,
});

/// A threshold line for charts, or a colour rule for number tiles.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DashboardWidgetChartThreshold {
    pub value: f64,
    pub operator: DashboardWidgetThresholdOperator,
    pub color: String,
    pub label: Option<String>,
}

/// Chart configuration of a stored widget. `row_limit` and `show_value_labels`
/// keep their snake_case wire names.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardWidgetChartConfig {
    /// Matches the widget's `chart_type`.
    pub r#type: DashboardWidgetChartType,
    /// Total-value charts and pivot tables.
    #[serde(rename = "row_limit")]
    pub row_limit: Option<i64>,
    #[serde(rename = "show_value_labels")]
    pub show_value_labels: Option<bool>,
    /// Histograms.
    pub bins: Option<i64>,
    /// Pivot tables.
    pub default_sort: Option<DashboardWidgetDefaultSort>,
    /// Number tiles: colour thresholds.
    pub thresholds: Option<Vec<DashboardWidgetChartThreshold>>,
    /// Line, area and vertical bar charts; `None` means linear.
    pub y_scale: Option<DashboardWidgetYScale>,
}

/// Chart configuration of a request. `type` defaults to the widget's chart type.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardWidgetChartConfigInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<DashboardWidgetChartType>,
    #[serde(rename = "row_limit", skip_serializing_if = "Option::is_none")]
    pub row_limit: Option<i64>,
    #[serde(rename = "show_value_labels", skip_serializing_if = "Option::is_none")]
    pub show_value_labels: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bins: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_sort: Option<DashboardWidgetDefaultSort>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thresholds: Option<Vec<DashboardWidgetChartThreshold>>,
    /// Line, area and vertical bar charts; `None` means linear.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y_scale: Option<DashboardWidgetYScale>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardWidget {
    pub id: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub name: String,
    pub description: String,
    /// Optimistic edit revision; classic widgets start at 0.
    pub revision: Option<i64>,
    /// Versioned definition (multi-query or markdown), when the widget has one.
    pub definition: Option<DashboardWidgetDefinition>,
    pub view: DashboardWidgetViewWithLegacy,
    pub dimensions: Vec<DashboardWidgetDimension>,
    pub metrics: Vec<DashboardWidgetMetric>,
    pub filters: Vec<DashboardWidgetFilter>,
    pub chart_type: DashboardWidgetChartType,
    pub chart_config: DashboardWidgetChartConfig,
}

/// A widget read by `GET /api/public/unstable/dashboard-widgets[/{widgetId}]`
/// (spec `unstableDashboardWidgetRead`), told apart by its `invalid` flag.
#[derive(Debug, Clone)]
#[allow(clippy::large_enum_variant)]
pub enum DashboardWidgetRead {
    Valid(DashboardWidget),
    /// A widget this server cannot interpret (`"invalid": true`).
    Invalid(InvalidDashboardWidget),
}

impl<'de> Deserialize<'de> for DashboardWidgetRead {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let invalid = value.get("invalid") == Some(&serde_json::Value::Bool(true));
        let read = if invalid {
            serde_json::from_value(value).map(Self::Invalid)
        } else {
            serde_json::from_value(value).map(Self::Valid)
        };
        read.map_err(serde::de::Error::custom)
    }
}

impl DashboardWidgetRead {
    /// The widget, unless the server could not interpret it.
    pub fn valid(&self) -> Option<&DashboardWidget> {
        match self {
            Self::Valid(widget) => Some(widget),
            Self::Invalid(_) => None,
        }
    }

    pub fn id(&self) -> &str {
        match self {
            Self::Valid(widget) => &widget.id,
            Self::Invalid(widget) => &widget.id,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Valid(widget) => &widget.name,
            Self::Invalid(widget) => &widget.name,
        }
    }
}

/// A stored widget this server cannot interpret: the original JSON fields are
/// returned as stored (spec `unstableInvalidDashboardWidget`).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvalidDashboardWidget {
    pub id: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub name: String,
    pub description: String,
    pub revision: Option<i64>,
    pub view: String,
    pub chart_type: String,
    #[serde(default)]
    pub definition: serde_json::Value,
    #[serde(default)]
    pub dimensions: serde_json::Value,
    #[serde(default)]
    pub metrics: serde_json::Value,
    #[serde(default)]
    pub filters: serde_json::Value,
    #[serde(default)]
    pub chart_config: serde_json::Value,
}

/// Versioned widget definition (spec `unstableWidgetDefinition`, discriminated by `kind`).
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind")]
pub enum DashboardWidgetDefinition {
    #[serde(rename = "multiQuery", rename_all = "camelCase")]
    MultiQuery {
        /// Always 1 today.
        schema_version: i64,
        config: DashboardMultiQueryConfig,
    },
    #[serde(rename = "markdown", rename_all = "camelCase")]
    Markdown {
        schema_version: i64,
        config: DashboardMarkdownConfig,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardMarkdownConfig {
    pub title: String,
    /// At most 100,000 characters.
    pub content: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardMultiQueryConfig {
    pub title: String,
    pub description: String,
    /// One to five independent source queries.
    pub queries: Vec<DashboardMultiQuerySource>,
    pub display: DashboardMultiQueryDisplay,
    /// Up to five calculations over the metrics of the chart.
    pub formulas: Option<Vec<DashboardMultiQueryFormula>>,
}

/// A source query of a multi-query widget (spec `unstableDashboardMultiQueryTabSource`).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardMultiQuerySource {
    pub id: String,
    pub label: String,
    pub view: WidgetQueryView,
    pub metrics: Vec<DashboardMultiQueryMetric>,
    pub dimensions: Vec<DashboardWidgetDimension>,
    pub filters: Vec<DashboardWidgetFilter>,
    pub order_by: Option<Vec<DashboardMultiQueryOrder>>,
    /// Kept for formulas without plotting its metrics.
    pub hidden: Option<bool>,
}

/// A metric of a source query (spec `unstableDashboardMultiQueryTabMetric`).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardMultiQueryMetric {
    /// At most 64 characters: a letter, then letters, digits and underscores.
    pub id: String,
    pub label: Option<String>,
    pub measure: String,
    pub aggregation: DashboardWidgetMetricAggregation,
    pub hidden: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardMultiQueryOrder {
    pub field: String,
    pub direction: DashboardMultiQuerySortDirection,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardMultiQueryFormula {
    pub id: String,
    /// Empty to display the expression with the current series names.
    pub label: String,
    /// Arithmetic on `queryId.metricId` references, numeric literals and parentheses.
    pub expression: String,
    pub format: DashboardMultiQueryFormulaFormat,
    pub hidden: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardMultiQueryDisplay {
    pub chart_type: DashboardWidgetChartType,
    pub default_sort: Option<DashboardWidgetDefaultSort>,
    pub show_value_labels: Option<bool>,
    /// Between 1 and 1000.
    pub row_limit: Option<i64>,
    /// Between 1 and 100.
    pub bins: Option<i64>,
    pub legend: Option<bool>,
    /// Hide table rows with a missing breakdown value.
    pub hide_unattributed_rows: Option<bool>,
    pub time_buckets: Option<DashboardTimeBuckets>,
}

/// Body of `POST /api/public/unstable/dashboard-widgets`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDashboardWidgetRequest {
    pub name: String,
    /// Server default `""`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub view: DashboardWidgetView,
    pub dimensions: Vec<DashboardWidgetDimension>,
    pub metrics: Vec<DashboardWidgetMetric>,
    pub filters: Vec<DashboardWidgetFilter>,
    pub chart_type: DashboardWidgetChartType,
    /// Defaults to the plain config of `chart_type`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chart_config: Option<DashboardWidgetChartConfigInput>,
}

/// Body of `PATCH /api/public/unstable/dashboard-widgets/{widgetId}`. Set at least
/// one field. Changing `chart_type` without `chart_config` resets the config.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDashboardWidgetRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<DashboardWidgetView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimensions: Option<Vec<DashboardWidgetDimension>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metrics: Option<Vec<DashboardWidgetMetric>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<Vec<DashboardWidgetFilter>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chart_type: Option<DashboardWidgetChartType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chart_config: Option<DashboardWidgetChartConfigInput>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteDashboardWidgetResponse {
    pub message: String,
}
