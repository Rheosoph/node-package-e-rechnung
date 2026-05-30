use super::*;

static PARSE_XRECHNUNG_UBL_SPEC: NodeSpec = NodeSpec {
    name: "parse_xrechnung_ubl",
    friendly_name: "Parse XRechnung UBL",
    description: "Parses a UBL-based XRechnung XML FlowPath into the normalized invoice model.",
    category: "E-Rechnung/Read",
    pins: FILE_TO_INVOICE_PINS,
    permissions: PERM_STORAGE_READ,
    score_profile: ScoreProfile::StorageRead,
    long_running: false,
};

catalog_node!(
    ParseXrechnungUblNode,
    PARSE_XRECHNUNG_UBL_SPEC,
    run_parse_invoice_file
);
