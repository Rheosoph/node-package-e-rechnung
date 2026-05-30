use super::*;

static RENDER_PREVIEW_SPEC: NodeSpec = NodeSpec {
    name: "render_invoice_preview",
    friendly_name: "Render Invoice Preview",
    description: "Renders a human-readable invoice preview to a FlowPath file.",
    category: "E-Rechnung/Review",
    pins: RENDER_PREVIEW_PINS,
    permissions: PERM_STORAGE_WRITE,
    score_profile: ScoreProfile::StorageWrite,
    long_running: false,
};

catalog_node!(
    RenderInvoicePreviewNode,
    RENDER_PREVIEW_SPEC,
    run_render_preview
);
