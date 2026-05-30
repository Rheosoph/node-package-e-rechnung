use super::*;

static FLAG_ANOMALIES_SPEC: NodeSpec = NodeSpec {
    name: "flag_invoice_anomalies",
    friendly_name: "Flag Anomalies",
    description: "Flags invoice anomalies such as missing totals, missing payment data, or unusual identifiers.",
    category: "E-Rechnung/Review",
    pins: ANOMALY_REPORT_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    FlagInvoiceAnomaliesNode,
    FLAG_ANOMALIES_SPEC,
    run_flag_anomalies
);
