use super::*;

static AUTO_EXTRACT_INVOICE_SPEC: NodeSpec = NodeSpec {
    name: "auto_extract_invoice",
    friendly_name: "Auto Extract Invoice",
    description: "Auto-detects invoice source format and extracts a normalized invoice from XML, hybrid PDF, or normalized JSON FlowPath files.",
    category: "E-Rechnung/Read",
    pins: AUTO_EXTRACT_INVOICE_PINS,
    permissions: PERM_STORAGE_READ,
    score_profile: ScoreProfile::StorageRead,
    long_running: false,
};

catalog_node!(
    AutoExtractInvoiceNode,
    AUTO_EXTRACT_INVOICE_SPEC,
    run_auto_extract_invoice
);
