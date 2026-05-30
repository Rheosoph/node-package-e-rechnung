use super::*;

static WRITE_XRECHNUNG_CII_SPEC: NodeSpec = NodeSpec {
    name: "write_xrechnung_cii",
    friendly_name: "Write XRechnung CII",
    description: "Writes a normalized invoice as an XRechnung-style CII XML FlowPath.",
    category: "E-Rechnung/Write",
    pins: WRITE_INVOICE_FILE_PINS,
    permissions: PERM_STORAGE_WRITE,
    score_profile: ScoreProfile::StorageWrite,
    long_running: false,
};

catalog_node!(
    WriteXrechnungCiiNode,
    WRITE_XRECHNUNG_CII_SPEC,
    run_write_cii
);
