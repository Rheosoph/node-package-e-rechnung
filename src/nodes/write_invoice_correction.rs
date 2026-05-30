use super::*;

static WRITE_INVOICE_CORRECTION_SPEC: NodeSpec = NodeSpec {
    name: "write_invoice_correction",
    friendly_name: "Write Invoice Correction",
    description: "Writes a correction or cancellation invoice as structured XML.",
    category: "E-Rechnung/Write",
    pins: WRITE_INVOICE_FILE_PINS,
    permissions: PERM_STORAGE_WRITE,
    score_profile: ScoreProfile::StorageWrite,
    long_running: false,
};

catalog_node!(
    WriteInvoiceCorrectionNode,
    WRITE_INVOICE_CORRECTION_SPEC,
    run_write_ubl
);
