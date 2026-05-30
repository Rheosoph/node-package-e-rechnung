use super::*;

static ARCHIVE_ORIGINAL_SPEC: NodeSpec = NodeSpec {
    name: "archive_original_invoice",
    friendly_name: "Archive Original Invoice",
    description: "Copies the original invoice FlowPath into an archive directory.",
    category: "E-Rechnung/Archive",
    pins: ARCHIVE_ORIGINAL_PINS,
    permissions: PERM_STORAGE_READ_WRITE,
    score_profile: ScoreProfile::StorageReadWrite,
    long_running: false,
};

catalog_node!(
    ArchiveOriginalInvoiceNode,
    ARCHIVE_ORIGINAL_SPEC,
    run_archive_file
);
