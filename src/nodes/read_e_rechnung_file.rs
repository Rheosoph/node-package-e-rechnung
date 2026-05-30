use super::*;

static READ_INVOICE_FILE_SPEC: NodeSpec = NodeSpec {
    name: "read_e_rechnung_file",
    friendly_name: "Read E-Rechnung File",
    description: "Reads an invoice XML or PDF FlowPath and returns raw text, metadata, and format detection without exposing bytes.",
    category: "E-Rechnung/Read",
    pins: READ_INVOICE_FILE_PINS,
    permissions: PERM_STORAGE_READ,
    score_profile: ScoreProfile::StorageRead,
    long_running: false,
};

catalog_node!(
    ReadInvoiceFileNode,
    READ_INVOICE_FILE_SPEC,
    run_read_invoice_file
);
