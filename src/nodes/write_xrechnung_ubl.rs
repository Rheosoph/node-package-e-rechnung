use super::*;

static WRITE_XRECHNUNG_UBL_SPEC: NodeSpec = NodeSpec {
    name: "write_xrechnung_ubl",
    friendly_name: "Write XRechnung UBL",
    description: "Writes a normalized invoice as an XRechnung-style UBL XML FlowPath.",
    category: "E-Rechnung/Write",
    pins: WRITE_INVOICE_FILE_PINS,
    permissions: PERM_STORAGE_WRITE,
    score_profile: ScoreProfile::StorageWrite,
    long_running: false,
};

catalog_node!(
    WriteXrechnungUblNode,
    WRITE_XRECHNUNG_UBL_SPEC,
    run_write_ubl
);
