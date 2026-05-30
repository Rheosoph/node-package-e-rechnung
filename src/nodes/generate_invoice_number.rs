use super::*;

static GENERATE_INVOICE_NUMBER_SPEC: NodeSpec = NodeSpec {
    name: "generate_invoice_number",
    friendly_name: "Generate Invoice Number",
    description: "Generates a formatted invoice number from a prefix, date, and sequence.",
    category: "E-Rechnung/Utilities",
    pins: GENERATE_INVOICE_NUMBER_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    GenerateInvoiceNumberNode,
    GENERATE_INVOICE_NUMBER_SPEC,
    run_generate_invoice_number
);
