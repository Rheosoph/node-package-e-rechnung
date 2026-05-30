use super::*;

static VALIDATE_TOTALS_SPEC: NodeSpec = NodeSpec {
    name: "validate_invoice_totals",
    friendly_name: "Validate Totals",
    description: "Recomputes invoice totals from lines and reports mismatches.",
    category: "E-Rechnung/Validate",
    pins: VALIDATE_TOTALS_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    ValidateInvoiceTotalsNode,
    VALIDATE_TOTALS_SPEC,
    run_validate_totals
);
