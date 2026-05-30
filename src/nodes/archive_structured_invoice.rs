use super::*;

static ARCHIVE_STRUCTURED_SPEC: NodeSpec = NodeSpec {
    name: "archive_structured_invoice",
    friendly_name: "Archive Structured Part",
    description: "Copies the structured invoice XML FlowPath into an archive directory.",
    category: "E-Rechnung/Archive",
    pins: ARCHIVE_STRUCTURED_PINS,
    permissions: PERM_STORAGE_READ_WRITE,
    score_profile: ScoreProfile::StorageReadWrite,
    long_running: false,
};

catalog_node!(
    ArchiveStructuredInvoiceNode,
    ARCHIVE_STRUCTURED_SPEC,
    run_archive_file
);
