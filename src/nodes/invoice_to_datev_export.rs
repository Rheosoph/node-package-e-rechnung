use super::*;

static INVOICE_TO_DATEV_SPEC: NodeSpec = NodeSpec {
    name: "invoice_to_datev_export",
    friendly_name: "Invoice To DATEV Export",
    description: "Exports booking-oriented invoice data to a DATEV-style CSV FlowPath.",
    category: "E-Rechnung/Transform",
    pins: EXPORT_FILE_PINS,
    permissions: PERM_STORAGE_WRITE,
    score_profile: ScoreProfile::StorageWrite,
    long_running: false,
};

catalog_node!(InvoiceToDatevNode, INVOICE_TO_DATEV_SPEC, run_export_csv);
