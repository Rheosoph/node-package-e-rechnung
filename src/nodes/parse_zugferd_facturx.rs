use super::*;

static PARSE_ZUGFERD_FACTURX_SPEC: NodeSpec = NodeSpec {
    name: "parse_zugferd_facturx",
    friendly_name: "Parse ZUGFeRD/Factur-X",
    description:
        "Parses standalone or extracted ZUGFeRD/Factur-X CII XML into the normalized invoice model.",
    category: "E-Rechnung/Read",
    pins: FILE_TO_INVOICE_PINS,
    permissions: PERM_STORAGE_READ,
    score_profile: ScoreProfile::StorageRead,
    long_running: false,
};

catalog_node!(
    ParseZugferdFacturxNode,
    PARSE_ZUGFERD_FACTURX_SPEC,
    run_parse_invoice_file
);
