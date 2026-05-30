use super::*;

static WRITE_INVOICE_JSON_SPEC: NodeSpec = NodeSpec {
    name: "write_invoice_json",
    friendly_name: "Write Invoice JSON",
    description: "Writes the normalized invoice model to a JSON FlowPath for debugging, APIs, and audit bundles.",
    category: "E-Rechnung/Write",
    pins: WRITE_JSON_PINS,
    permissions: PERM_STORAGE_WRITE,
    score_profile: ScoreProfile::StorageWrite,
    long_running: false,
};

catalog_node!(
    WriteInvoiceJsonNode,
    WRITE_INVOICE_JSON_SPEC,
    run_write_invoice_json
);
