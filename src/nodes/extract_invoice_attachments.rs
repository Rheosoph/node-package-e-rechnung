use super::*;

static EXTRACT_ATTACHMENTS_SPEC: NodeSpec = NodeSpec {
    name: "extract_invoice_attachments",
    friendly_name: "Extract Invoice Attachments",
    description: "Extracts supporting attachments from invoice XML/PDF into FlowPath files.",
    category: "E-Rechnung/Read",
    pins: EXTRACT_ATTACHMENTS_PINS,
    permissions: PERM_STORAGE_READ_WRITE,
    score_profile: ScoreProfile::StorageReadWrite,
    long_running: true,
};

catalog_node!(
    ExtractInvoiceAttachmentsNode,
    EXTRACT_ATTACHMENTS_SPEC,
    run_pending_host_feature
);
