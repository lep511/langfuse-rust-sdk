#![cfg(feature = "unstable")]
//! Serde tests for the unstable API models (feature `unstable`).

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::json;

fn assert_enum<T>(cases: &[(T, &str)], unknown: T)
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    for (variant, wire) in cases {
        assert_eq!(serde_json::to_value(variant).unwrap(), *wire, "{variant:?}");
        let back: T = serde_json::from_value((*wire).into()).unwrap();
        assert_eq!(&back, variant);
    }
    let parsed: T = serde_json::from_str(r#""SOME_FUTURE_VALUE""#).unwrap();
    assert_eq!(parsed, unknown);
    assert!(serde_json::to_value(&unknown).is_err());
}

fn assert_serialized<T: Serialize + std::fmt::Debug>(cases: &[(T, &str)]) {
    for (variant, wire) in cases {
        assert_eq!(serde_json::to_value(variant).unwrap(), *wire, "{variant:?}");
    }
}

// ═══════════════════════════════════════════════════════════════════════
//  Billable units
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn billable_units_granularity_serializes() {
    use langfuse_rust_sdk::models::unstable_billable_units::BillableUnitsGranularity;
    assert_serialized(&[
        (BillableUnitsGranularity::Hour, "hour"),
        (BillableUnitsGranularity::Day, "day"),
        (BillableUnitsGranularity::Week, "week"),
        (BillableUnitsGranularity::Month, "month"),
    ]);
}

// ═══════════════════════════════════════════════════════════════════════
//  Dashboard widgets
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn dashboard_widget_enums() {
    use langfuse_rust_sdk::models::unstable_dashboard_widgets::*;
    assert_serialized(&[
        (DashboardWidgetView::Observations, "observations"),
        (DashboardWidgetView::ScoresNumeric, "scores-numeric"),
        (DashboardWidgetView::ScoresBoolean, "scores-boolean"),
        (DashboardWidgetView::ScoresCategorical, "scores-categorical"),
        (DashboardWidgetView::BillableUnits, "billable-units"),
    ]);
    assert_enum(
        &[
            (DashboardWidgetViewWithLegacy::Observations, "observations"),
            (
                DashboardWidgetViewWithLegacy::ScoresNumeric,
                "scores-numeric",
            ),
            (
                DashboardWidgetViewWithLegacy::ScoresBoolean,
                "scores-boolean",
            ),
            (
                DashboardWidgetViewWithLegacy::ScoresCategorical,
                "scores-categorical",
            ),
            (
                DashboardWidgetViewWithLegacy::BillableUnits,
                "billable-units",
            ),
            (DashboardWidgetViewWithLegacy::Traces, "traces"),
        ],
        DashboardWidgetViewWithLegacy::Unknown,
    );
    assert_enum(
        &[
            (WidgetQueryView::Observations, "observations"),
            (WidgetQueryView::Traces, "traces"),
            (WidgetQueryView::Scores, "scores"),
            (WidgetQueryView::ScoresNumeric, "scores-numeric"),
            (WidgetQueryView::ScoresBoolean, "scores-boolean"),
            (WidgetQueryView::ScoresCategorical, "scores-categorical"),
            (WidgetQueryView::BillableUnits, "billable-units"),
        ],
        WidgetQueryView::Unknown,
    );
    assert_enum(
        &[
            (DashboardMultiQueryFormulaFormat::Number, "number"),
            (DashboardMultiQueryFormulaFormat::Percent, "percent"),
        ],
        DashboardMultiQueryFormulaFormat::Unknown,
    );
    assert_enum(
        &[
            (DashboardMultiQuerySortDirection::Asc, "asc"),
            (DashboardMultiQuerySortDirection::Desc, "desc"),
        ],
        DashboardMultiQuerySortDirection::Unknown,
    );
    assert_enum(
        &[
            (DashboardTimeBuckets::Auto, "auto"),
            (DashboardTimeBuckets::Dashboard, "dashboard"),
            (DashboardTimeBuckets::Hour, "hour"),
            (DashboardTimeBuckets::Day, "day"),
            (DashboardTimeBuckets::Week, "week"),
            (DashboardTimeBuckets::Month, "month"),
        ],
        DashboardTimeBuckets::Unknown,
    );
    assert_enum(
        &[
            (DashboardWidgetChartType::LineTimeSeries, "LINE_TIME_SERIES"),
            (DashboardWidgetChartType::AreaTimeSeries, "AREA_TIME_SERIES"),
            (DashboardWidgetChartType::BarTimeSeries, "BAR_TIME_SERIES"),
            (DashboardWidgetChartType::HorizontalBar, "HORIZONTAL_BAR"),
            (DashboardWidgetChartType::VerticalBar, "VERTICAL_BAR"),
            (DashboardWidgetChartType::Pie, "PIE"),
            (DashboardWidgetChartType::Number, "NUMBER"),
            (DashboardWidgetChartType::Histogram, "HISTOGRAM"),
            (DashboardWidgetChartType::PivotTable, "PIVOT_TABLE"),
        ],
        DashboardWidgetChartType::Unknown,
    );
    assert_enum(
        &[
            (DashboardWidgetMetricAggregation::Sum, "sum"),
            (DashboardWidgetMetricAggregation::Avg, "avg"),
            (DashboardWidgetMetricAggregation::Count, "count"),
            (DashboardWidgetMetricAggregation::Max, "max"),
            (DashboardWidgetMetricAggregation::Min, "min"),
            (DashboardWidgetMetricAggregation::P50, "p50"),
            (DashboardWidgetMetricAggregation::P75, "p75"),
            (DashboardWidgetMetricAggregation::P90, "p90"),
            (DashboardWidgetMetricAggregation::P95, "p95"),
            (DashboardWidgetMetricAggregation::P99, "p99"),
            (DashboardWidgetMetricAggregation::Histogram, "histogram"),
            (DashboardWidgetMetricAggregation::Uniq, "uniq"),
        ],
        DashboardWidgetMetricAggregation::Unknown,
    );
    assert_enum(
        &[
            (DashboardWidgetSortOrder::Asc, "ASC"),
            (DashboardWidgetSortOrder::Desc, "DESC"),
        ],
        DashboardWidgetSortOrder::Unknown,
    );
    assert_enum(
        &[
            (DashboardWidgetThresholdOperator::Gt, "GT"),
            (DashboardWidgetThresholdOperator::Gte, "GTE"),
            (DashboardWidgetThresholdOperator::Lt, "LT"),
            (DashboardWidgetThresholdOperator::Lte, "LTE"),
            (DashboardWidgetThresholdOperator::Eq, "EQ"),
            (DashboardWidgetThresholdOperator::Neq, "NEQ"),
        ],
        DashboardWidgetThresholdOperator::Unknown,
    );
    assert_enum(
        &[
            (DashboardWidgetYScale::Linear, "linear"),
            (DashboardWidgetYScale::Log, "log"),
        ],
        DashboardWidgetYScale::Unknown,
    );
}

#[test]
fn chart_config_y_scale() {
    use langfuse_rust_sdk::models::unstable_dashboard_widgets::*;
    let input = DashboardWidgetChartConfigInput {
        r#type: Some(DashboardWidgetChartType::LineTimeSeries),
        y_scale: Some(DashboardWidgetYScale::Log),
        ..Default::default()
    };
    assert_eq!(
        serde_json::to_value(&input).unwrap(),
        json!({"type": "LINE_TIME_SERIES", "yScale": "log"})
    );

    let config: DashboardWidgetChartConfig =
        serde_json::from_value(json!({"type": "VERTICAL_BAR", "yScale": "log"})).unwrap();
    assert_eq!(config.y_scale, Some(DashboardWidgetYScale::Log));
    // Absent (servers older than the spec) or null means linear.
    for wire in [
        json!({"type": "AREA_TIME_SERIES"}),
        json!({"type": "AREA_TIME_SERIES", "yScale": null}),
    ] {
        let config: DashboardWidgetChartConfig = serde_json::from_value(wire).unwrap();
        assert_eq!(config.y_scale, None);
    }
}

#[test]
fn chart_threshold_roundtrip() {
    use langfuse_rust_sdk::models::unstable_dashboard_widgets::*;
    let wire = json!({"value": 0.95, "operator": "GTE", "color": "amber", "label": "warning"});
    let t: DashboardWidgetChartThreshold = serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(t.operator, DashboardWidgetThresholdOperator::Gte);
    assert_eq!(t.color, "amber");
    assert_eq!(t.label.as_deref(), Some("warning"));
    assert_eq!(serde_json::to_value(&t).unwrap(), wire);

    let no_label = json!({"value": 1.5, "operator": "GT", "color": "red"});
    let t: DashboardWidgetChartThreshold = serde_json::from_value(no_label).unwrap();
    assert_eq!(t.label, None);
}

#[test]
fn chart_config_input_type_is_optional() {
    use langfuse_rust_sdk::models::unstable_dashboard_widgets::*;
    let input = DashboardWidgetChartConfigInput {
        r#type: Some(DashboardWidgetChartType::Histogram),
        bins: Some(20),
        ..Default::default()
    };
    assert_eq!(
        serde_json::to_value(&input).unwrap(),
        json!({"type": "HISTOGRAM", "bins": 20})
    );
    assert_eq!(
        serde_json::to_value(DashboardWidgetChartConfigInput::default()).unwrap(),
        json!({})
    );
    let with_thresholds = DashboardWidgetChartConfigInput {
        r#type: Some(DashboardWidgetChartType::Number),
        thresholds: Some(vec![DashboardWidgetChartThreshold {
            value: 0.9,
            operator: DashboardWidgetThresholdOperator::Gte,
            color: "amber".into(),
            label: Some("warning".into()),
        }]),
        ..Default::default()
    };
    let v = serde_json::to_value(&with_thresholds).unwrap();
    assert_eq!(v["thresholds"][0]["operator"], "GTE");
}

#[test]
fn widget_filter_roundtrip() {
    use langfuse_rust_sdk::models::unstable_common::DashboardWidgetFilter;
    let wire = json!({"column": "metadata", "operator": "=", "type": "stringObject", "value": "x", "key": "tier"});
    let filter: DashboardWidgetFilter = serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(filter.key.as_deref(), Some("tier"));
    assert_eq!(serde_json::to_value(&filter).unwrap(), wire);
}

#[test]
fn widget_null_filter_value_is_optional() {
    use langfuse_rust_sdk::models::unstable_common::DashboardWidgetFilter;
    // A `null` filter may omit `value` or send `""`; both shapes round-trip.
    let omitted = json!({"column": "endTime", "operator": "is null", "type": "null"});
    let filter: DashboardWidgetFilter = serde_json::from_value(omitted.clone()).unwrap();
    assert_eq!(filter.value, None);
    assert_eq!(serde_json::to_value(&filter).unwrap(), omitted);

    let empty = json!({"column": "endTime", "operator": "is null", "type": "null", "value": ""});
    let filter: DashboardWidgetFilter = serde_json::from_value(empty.clone()).unwrap();
    assert_eq!(filter.value, Some(json!("")));
    assert_eq!(serde_json::to_value(&filter).unwrap(), empty);

    // An explicit JSON null reads as no value.
    let null = json!({"column": "endTime", "operator": "is null", "type": "null", "value": null, "key": null});
    let filter: DashboardWidgetFilter = serde_json::from_value(null).unwrap();
    assert_eq!((filter.value, filter.key), (None, None));
}

// ═══════════════════════════════════════════════════════════════════════
//  Dashboards
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn dashboard_placement_both_variants_roundtrip() {
    use langfuse_rust_sdk::models::unstable_dashboards::DashboardPlacement;
    let widget = json!({"type": "widget", "id": "a", "widgetId": "w", "x": 0, "y": 1, "width": 6, "height": 4});
    let preset = json!({"type": "preset", "id": "b", "presetId": "p", "x": 6, "y": 1, "width": 6, "height": 4});
    for wire in [widget, preset] {
        let placement: DashboardPlacement = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(serde_json::to_value(&placement).unwrap(), wire);
    }
    let unknown = json!({"type": "image", "id": "c", "x": 0, "y": 0, "width": 1, "height": 1});
    assert!(serde_json::from_value::<DashboardPlacement>(unknown).is_err());
}

#[test]
fn create_placement_request_helpers() {
    use langfuse_rust_sdk::models::unstable_dashboards::CreateDashboardPlacementRequest;
    assert_eq!(
        serde_json::to_value(CreateDashboardPlacementRequest::preset("latency")).unwrap(),
        json!({"type": "preset", "presetId": "latency"})
    );
}

// ═══════════════════════════════════════════════════════════════════════
//  Topics
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn topic_enums() {
    use langfuse_rust_sdk::models::unstable_topics::*;
    assert_serialized(&[
        (TopicsOrderBy::TraceCountDesc, "traceCount.desc"),
        (TopicsOrderBy::TraceCountAsc, "traceCount.asc"),
        (TopicsOrderBy::NameAsc, "name.asc"),
        (TopicsOrderBy::NameDesc, "name.desc"),
    ]);
    assert_serialized(&[
        (TopicResultsOrderBy::TimestampDesc, "timestamp.desc"),
        (TopicResultsOrderBy::TimestampAsc, "timestamp.asc"),
    ]);
    assert_enum(
        &[
            (TopicSummaryState::Complete, "complete"),
            (TopicSummaryState::NotApplicable, "not_applicable"),
            (TopicSummaryState::InsufficientInput, "insufficient_input"),
            (TopicSummaryState::EmptyInput, "empty_input"),
            (TopicSummaryState::InputTooLarge, "input_too_large"),
        ],
        TopicSummaryState::Unknown,
    );
    assert_enum(
        &[
            (TopicAssignmentStatus::Assigned, "assigned"),
            (TopicAssignmentStatus::Outlier, "outlier"),
        ],
        TopicAssignmentStatus::Unknown,
    );
    assert_enum(
        &[
            (TopicMapKind::Live, "live"),
            (TopicMapKind::Snapshot, "snapshot"),
        ],
        TopicMapKind::Unknown,
    );
    assert_enum(
        &[
            (TopicFacetClusteringMode::Global, "global"),
            (TopicFacetClusteringMode::PerLabel, "per_label"),
        ],
        TopicFacetClusteringMode::Unknown,
    );
    assert_enum(
        &[
            (TopicFacetLabelColor::Violet, "violet"),
            (TopicFacetLabelColor::Blue, "blue"),
            (TopicFacetLabelColor::Amber, "amber"),
            (TopicFacetLabelColor::Pink, "pink"),
            (TopicFacetLabelColor::Green, "green"),
            (TopicFacetLabelColor::Teal, "teal"),
        ],
        TopicFacetLabelColor::Unknown,
    );
    assert_serialized(&[
        (TopicSnapshotSelection::Random, "random"),
        (TopicSnapshotSelection::Latest, "latest"),
    ]);
}
