use super::*;

static INVOICE_TO_CSV_SPEC: NodeSpec = NodeSpec {
    name: "invoice_to_csv",
    friendly_name: "Invoice To CSV",
    description: "Exports invoice header and line data to a CSV FlowPath.",
    category: "E-Rechnung/Transform",
    pins: EXPORT_FILE_PINS,
    permissions: PERM_STORAGE_WRITE,
    score_profile: ScoreProfile::StorageWrite,
    long_running: false,
};

catalog_node!(InvoiceToCsvNode, INVOICE_TO_CSV_SPEC, run_export_csv);
