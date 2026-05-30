use super::*;

static FETCH_EMAIL_SPEC: NodeSpec = NodeSpec {
    name: "fetch_invoices_email",
    friendly_name: "Fetch From Email Inbox",
    description: "Fetches invoice files from an email inbox into FlowPath storage.",
    category: "E-Rechnung/Transport",
    pins: EMAIL_FETCH_PINS,
    permissions: PERM_NETWORK_OAUTH_READ_WRITE,
    score_profile: ScoreProfile::Network,
    long_running: true,
};

catalog_node!(
    FetchInvoicesEmailNode,
    FETCH_EMAIL_SPEC,
    run_pending_host_feature
);
