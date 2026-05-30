use super::*;

static RENDER_VALIDATION_REPORT_SPEC: NodeSpec = NodeSpec {
    name: "render_validation_report",
    friendly_name: "Render Validation Report",
    description: "Renders a structured validation report to a FlowPath file.",
    category: "E-Rechnung/Validate",
    pins: RENDER_VALIDATION_REPORT_PINS,
    permissions: PERM_STORAGE_WRITE,
    score_profile: ScoreProfile::StorageWrite,
    long_running: false,
};

catalog_node!(
    RenderValidationReportNode,
    RENDER_VALIDATION_REPORT_SPEC,
    run_render_validation_report
);
