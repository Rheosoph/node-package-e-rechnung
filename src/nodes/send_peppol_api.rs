use super::*;

static SEND_PEPPOL_SPEC: NodeSpec = NodeSpec {
    name: "send_peppol_api",
    friendly_name: "Send Via Peppol API",
    description: "Sends an invoice file through a Peppol access-point API.",
    category: "E-Rechnung/Transport",
    pins: TRANSPORT_SEND_PINS,
    permissions: PERM_NETWORK_READ,
    score_profile: ScoreProfile::Network,
    long_running: true,
};

catalog_node!(
    SendPeppolApiNode,
    SEND_PEPPOL_SPEC,
    run_pending_host_feature
);
