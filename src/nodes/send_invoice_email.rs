use super::*;

static SEND_EMAIL_SPEC: NodeSpec = NodeSpec {
    name: "send_invoice_email",
    friendly_name: "Send Via Email",
    description: "Sends an invoice file using an email provider integration.",
    category: "E-Rechnung/Transport",
    pins: TRANSPORT_SEND_PINS,
    permissions: PERM_NETWORK_OAUTH_READ_WRITE,
    score_profile: ScoreProfile::Network,
    long_running: true,
};

catalog_node!(
    SendInvoiceEmailNode,
    SEND_EMAIL_SPEC,
    run_pending_host_feature
);
