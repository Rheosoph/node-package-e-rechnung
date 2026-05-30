use super::*;

static BUILD_INVOICE_SPEC: NodeSpec = NodeSpec {
    name: "build_invoice_document",
    friendly_name: "Build Invoice Document",
    description: "Builds the normalized E-Rechnung invoice model from structured input fields.",
    category: "E-Rechnung/Write",
    pins: BUILD_INVOICE_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    BuildInvoiceDocumentNode,
    BUILD_INVOICE_SPEC,
    run_build_invoice
);
