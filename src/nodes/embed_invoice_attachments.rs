use super::*;

static EMBED_ATTACHMENTS_SPEC: NodeSpec = NodeSpec {
    name: "embed_invoice_attachments",
    friendly_name: "Embed Invoice Attachments",
    description:
        "Adds supporting document FlowPath references to a normalized invoice before writing.",
    category: "E-Rechnung/Write",
    pins: EMBED_ATTACHMENTS_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    EmbedInvoiceAttachmentsNode,
    EMBED_ATTACHMENTS_SPEC,
    run_embed_attachments
);
