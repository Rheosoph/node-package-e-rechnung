use super::*;

static SUBMIT_PORTAL_SPEC: NodeSpec = NodeSpec {
    name: "submit_invoice_portal",
    friendly_name: "Submit To Portal/API",
    description: "Submits an invoice file to a portal or provider API.",
    category: "E-Rechnung/Transport",
    pins: PORTAL_SUBMIT_PINS,
    permissions: PERM_NETWORK_READ,
    score_profile: ScoreProfile::Network,
    long_running: true,
};

catalog_node!(
    SubmitInvoicePortalNode,
    SUBMIT_PORTAL_SPEC,
    run_pending_host_feature
);
