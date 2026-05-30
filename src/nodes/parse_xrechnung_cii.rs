use super::*;

static PARSE_XRECHNUNG_CII_SPEC: NodeSpec = NodeSpec {
    name: "parse_xrechnung_cii",
    friendly_name: "Parse XRechnung CII",
    description: "Parses a CII-based XRechnung XML FlowPath into the normalized invoice model.",
    category: "E-Rechnung/Read",
    pins: FILE_TO_INVOICE_PINS,
    permissions: PERM_STORAGE_READ,
    score_profile: ScoreProfile::StorageRead,
    long_running: false,
};

catalog_node!(
    ParseXrechnungCiiNode,
    PARSE_XRECHNUNG_CII_SPEC,
    run_parse_invoice_file
);
