use super::*;

static CALCULATE_VAT_BREAKDOWN_SPEC: NodeSpec = NodeSpec {
    name: "calculate_vat_breakdown",
    friendly_name: "Calculate VAT Breakdown",
    description: "Calculates VAT breakdown rows from normalized invoice lines.",
    category: "E-Rechnung/Utilities",
    pins: CALCULATE_VAT_BREAKDOWN_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    CalculateVatBreakdownNode,
    CALCULATE_VAT_BREAKDOWN_SPEC,
    run_calculate_vat_breakdown
);
