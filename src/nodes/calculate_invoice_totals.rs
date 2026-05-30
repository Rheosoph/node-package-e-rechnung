use super::*;

static CALCULATE_TOTALS_SPEC: NodeSpec = NodeSpec {
    name: "calculate_invoice_totals",
    friendly_name: "Calculate Totals",
    description: "Calculates invoice monetary totals from normalized line data.",
    category: "E-Rechnung/Utilities",
    pins: CALCULATE_TOTALS_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    CalculateInvoiceTotalsNode,
    CALCULATE_TOTALS_SPEC,
    run_calculate_totals
);
