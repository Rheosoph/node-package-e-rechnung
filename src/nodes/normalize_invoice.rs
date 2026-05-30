use super::*;

static NORMALIZE_INVOICE_SPEC: NodeSpec = NodeSpec {
    name: "normalize_invoice",
    friendly_name: "Normalize Invoice",
    description: "Normalizes metadata, currency, and profile labels in the invoice model.",
    category: "E-Rechnung/Transform",
    pins: INVOICE_TO_INVOICE_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    NormalizeInvoiceNode,
    NORMALIZE_INVOICE_SPEC,
    run_normalize_invoice
);
