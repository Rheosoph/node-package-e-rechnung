use super::*;

static REDACT_FOR_LOGS_SPEC: NodeSpec = NodeSpec {
    name: "redact_invoice_for_logs",
    friendly_name: "Redact Invoice For Logs",
    description: "Redacts selected personal, tax, and bank fields from a normalized invoice.",
    category: "E-Rechnung/Archive",
    pins: REDACT_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    RedactInvoiceForLogsNode,
    REDACT_FOR_LOGS_SPEC,
    run_redact_invoice
);
