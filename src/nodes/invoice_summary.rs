use super::*;

static INVOICE_SUMMARY_SPEC: NodeSpec = NodeSpec {
    name: "invoice_summary",
    friendly_name: "Invoice Summary",
    description:
        "Creates a compact summary from the normalized invoice model for routing and review.",
    category: "E-Rechnung/Read",
    pins: INVOICE_SUMMARY_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    InvoiceSummaryNode,
    INVOICE_SUMMARY_SPEC,
    run_invoice_summary
);
