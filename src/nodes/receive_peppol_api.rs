use super::*;

static RECEIVE_PEPPOL_SPEC: NodeSpec = NodeSpec {
    name: "receive_peppol_api",
    friendly_name: "Receive Via Peppol API",
    description: "Receives invoice files from a Peppol access-point API into FlowPath storage.",
    category: "E-Rechnung/Transport",
    pins: TRANSPORT_SEND_PINS,
    permissions: PERM_NETWORK_READ_WRITE,
    score_profile: ScoreProfile::Network,
    long_running: true,
};

catalog_node!(
    ReceivePeppolApiNode,
    RECEIVE_PEPPOL_SPEC,
    run_pending_host_feature
);
