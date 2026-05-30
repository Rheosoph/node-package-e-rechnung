use super::*;

static READ_INVOICE_FOLDER_SPEC: NodeSpec = NodeSpec {
    name: "read_invoice_folder",
    friendly_name: "Read Invoice Folder",
    description: "Reads invoice files from a FlowPath directory and returns raw document handles and batch diagnostics.",
    category: "E-Rechnung/Read",
    pins: READ_FOLDER_PINS,
    permissions: PERM_STORAGE_READ,
    score_profile: ScoreProfile::StorageRead,
    long_running: true,
};

catalog_node!(
    ReadInvoiceFolderNode,
    READ_INVOICE_FOLDER_SPEC,
    run_read_invoice_folder
);
